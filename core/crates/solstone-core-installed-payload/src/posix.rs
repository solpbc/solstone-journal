// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Unsigned POSIX installed-payload manifest and member resolver.
//!
//! The package root is the directory that contains `bin/`, `lib/`, and
//! `share/`. Discovery looks only at the parent directory name `bin`. It does
//! not walk ancestors, read an environment variable, or consult a config key.
//! Digest state lives on the operation value the caller holds.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::code;
use crate::guidance;

pub const COMPILED_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PRODUCT: &str = "solstone-journal";
pub const INSTALLED_PAYLOAD_SCHEMA: &str = "solstone.installed-payload.v1";
pub const INSTALLED_PAYLOAD_MANIFEST: &str = "share/solstone-journal/installed-payload.json";
pub const INSTALLED_PAYLOAD_SIGNATURE: &str =
    "share/solstone-journal/installed-payload.json.minisig";
pub const TARGET_LINUX_X86_64: &str = "linux-x86_64";
pub const TARGET_LINUX_AARCH64: &str = "linux-aarch64";
pub const TARGET_MACOS_ARM64: &str = "macos-arm64";

const DELETED_SUFFIX: &str = " (deleted)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutablePlatform {
    Linux,
    Macos,
    Windows,
}

#[must_use]
pub fn host_executable_platform() -> ExecutablePlatform {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        ExecutablePlatform::Linux
    }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        ExecutablePlatform::Macos
    }
    #[cfg(target_os = "windows")]
    {
        ExecutablePlatform::Windows
    }
}

#[must_use]
pub fn canonical_target(id: &str) -> Option<&'static str> {
    match id {
        TARGET_LINUX_X86_64 => Some(TARGET_LINUX_X86_64),
        TARGET_LINUX_AARCH64 => Some(TARGET_LINUX_AARCH64),
        TARGET_MACOS_ARM64 => Some(TARGET_MACOS_ARM64),
        crate::TARGET_WINDOWS_X86_64 => Some(crate::TARGET_WINDOWS_X86_64),
        crate::TARGET_WINDOWS_AARCH64 => Some(crate::TARGET_WINDOWS_AARCH64),
        _ => None,
    }
}

#[derive(Debug)]
pub struct InstalledPayloadRefusal {
    pub code: &'static str,
    pub guidance: &'static str,
    pub path: Option<String>,
    pub versions: Option<Box<(String, String)>>,
    pub targets: Option<Box<(String, String)>>,
    pub io: Option<Box<io::Error>>,
}

impl fmt::Display for InstalledPayloadRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.code)?;
        if let Some(path) = &self.path {
            write!(formatter, " {path}")?;
        }
        if let Some((expected, found)) = self.versions.as_deref() {
            write!(formatter, " {expected} {found}")?;
        }
        if let Some((expected, found)) = self.targets.as_deref() {
            write!(formatter, " {expected} {found}")?;
        }
        if let Some(error) = &self.io {
            write!(formatter, " {error}")?;
        }
        Ok(())
    }
}

impl std::error::Error for InstalledPayloadRefusal {}

fn refusal(
    code_token: &'static str,
    guidance_text: &'static str,
    path: Option<String>,
) -> InstalledPayloadRefusal {
    InstalledPayloadRefusal {
        code: code_token,
        guidance: guidance_text,
        path,
        versions: None,
        targets: None,
        io: None,
    }
}

fn manifest_missing(path: impl Into<String>, restart: bool) -> InstalledPayloadRefusal {
    refusal(
        code::MANIFEST_MISSING,
        if restart {
            guidance::RESTART_UPDATE
        } else {
            guidance::MANIFEST_MISSING
        },
        Some(path.into()),
    )
}

fn manifest_invalid() -> InstalledPayloadRefusal {
    refusal(code::MANIFEST_INVALID, guidance::MANIFEST_INVALID, None)
}

fn unsupported(path: &Path) -> InstalledPayloadRefusal {
    refusal(
        code::UNSUPPORTED_LOCATION,
        guidance::UNSUPPORTED_LOCATION,
        Some(path.display().to_string()),
    )
}

fn unsafe_path(path: &str) -> InstalledPayloadRefusal {
    refusal(
        code::UNSAFE_PATH,
        guidance::UNSAFE_PATH,
        Some(path.to_owned()),
    )
}

fn unexpected_file(path: &str) -> InstalledPayloadRefusal {
    refusal(
        code::UNEXPECTED_FILE,
        guidance::PACKAGE_MISMATCH,
        Some(path.to_owned()),
    )
}

fn member_missing(path: &str) -> InstalledPayloadRefusal {
    refusal(
        code::MEMBER_MISSING,
        guidance::PACKAGE_MISMATCH,
        Some(path.to_owned()),
    )
}

fn member_changed(path: &str) -> InstalledPayloadRefusal {
    // A same-version respin is supposed to look like a changed member.
    // The version did not move, so the installed bytes no longer match.
    refusal(
        code::MEMBER_CHANGED,
        guidance::PACKAGE_MISMATCH,
        Some(path.to_owned()),
    )
}

fn unreadable(path: &str, error: io::Error) -> InstalledPayloadRefusal {
    InstalledPayloadRefusal {
        code: code::MEMBER_UNREADABLE,
        guidance: guidance::MEMBER_UNREADABLE,
        path: Some(path.to_owned()),
        versions: None,
        targets: None,
        io: Some(Box::new(error)),
    }
}

#[derive(Debug, Serialize)]
struct RenderedManifest<'a> {
    schema: &'a str,
    product: &'a str,
    version: &'a str,
    target: &'a str,
    source_commit: &'a str,
    files: Vec<RenderedFile>,
}

#[derive(Debug, Serialize)]
struct RenderedFile {
    path: String,
    bytes: u64,
    sha256: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParsedManifest {
    schema: String,
    product: String,
    version: String,
    target: String,
    source_commit: String,
    files: Vec<ParsedFile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParsedFile {
    path: String,
    bytes: u64,
    sha256: String,
}

#[derive(Debug, Clone)]
struct ListedFile {
    bytes: u64,
    sha256: String,
}

#[derive(Debug)]
pub struct InstalledPackage {
    root: PathBuf,
    files: BTreeMap<String, ListedFile>,
    seen: Mutex<BTreeMap<String, String>>,
}

#[derive(Debug)]
enum InstalledMemberSource {
    Posix(InstalledPackage),
    Windows(crate::windows_payload::VerifiedWindowsPayload),
}

/// One verified final member of the installation running this process.
/// No caller-supplied package root or digest constructs this value.
#[derive(Debug)]
pub struct CurrentInstalledMember {
    source: InstalledMemberSource,
    relative: String,
    path: PathBuf,
    bytes: u64,
    sha256: String,
}

/// The exact helper bundle members used by describe. Each member has been
/// admitted from the running package manifest and digest checked before this
/// value is returned.
#[derive(Debug)]
pub struct CurrentScreenOcrBundle {
    pub helper: CurrentInstalledMember,
    pub recipe: CurrentInstalledMember,
    pub detector: CurrentInstalledMember,
    pub recognizer: CurrentInstalledMember,
    pub dictionary: CurrentInstalledMember,
    pub script_classifier: CurrentInstalledMember,
    pub runtime_library: CurrentInstalledMember,
    pub runtime_dependency: Option<CurrentInstalledMember>,
}

fn map_windows_payload_error(
    relative: &str,
    error: crate::windows_payload::WindowsPayloadError,
) -> InstalledPayloadRefusal {
    use crate::windows_payload::WindowsPayloadRefusal;
    let code = match error.kind {
        WindowsPayloadRefusal::Signature
        | WindowsPayloadRefusal::Manifest
        | WindowsPayloadRefusal::Schema
        | WindowsPayloadRefusal::Missing
        | WindowsPayloadRefusal::Empty
        | WindowsPayloadRefusal::UnsortedOrDuplicate
        | WindowsPayloadRefusal::CaseCollision
        | WindowsPayloadRefusal::Target
        | WindowsPayloadRefusal::SourceCommit
        | WindowsPayloadRefusal::LockDigest => code::MANIFEST_INVALID,
        WindowsPayloadRefusal::MissingMember => code::MEMBER_MISSING,
        WindowsPayloadRefusal::Digest | WindowsPayloadRefusal::Bytes => code::MEMBER_CHANGED,
        WindowsPayloadRefusal::UnsafePath
        | WindowsPayloadRefusal::ReparseOrSymlink
        | WindowsPayloadRefusal::NotRegular => code::UNSAFE_PATH,
        WindowsPayloadRefusal::UnexpectedMember => code::UNEXPECTED_FILE,
    };
    let guidance = match code {
        code::MANIFEST_INVALID => guidance::MANIFEST_INVALID,
        code::MEMBER_MISSING => guidance::MANIFEST_MISSING,
        code::MEMBER_CHANGED => guidance::PACKAGE_MISMATCH,
        code::UNSAFE_PATH => guidance::UNSAFE_PATH,
        _ => guidance::MANIFEST_INVALID,
    };
    refusal(code, guidance, Some(relative.to_string()))
}

pub fn resolve_screen_ocr_bundle_from_executable(
    executable: &Path,
    target: &str,
    gnu: bool,
) -> Result<CurrentScreenOcrBundle, InstalledPayloadRefusal> {
    let layout = crate::screen_ocr_layout::admit_screen_ocr(target, gnu).ok_or_else(|| {
        refusal(
            code::SCREEN_OCR_UNQUALIFIED,
            guidance::SCREEN_OCR_UNAVAILABLE,
            None,
        )
    })?;

    if let Some(architecture) = crate::WindowsArchitecture::from_target_id(target) {
        let root = windows_package_root(executable)?;
        let verified =
            crate::windows_payload::verify_windows_payload_for_architecture(&root, architecture)
                .map_err(|error| {
                    map_windows_payload_error(executable.to_str().unwrap_or_default(), error)
                })?;

        let resolve_win_member =
            |relative: &'static str| -> Result<CurrentInstalledMember, InstalledPayloadRefusal> {
                let path = verified
                    .declared_path(relative)
                    .map_err(|error| map_windows_payload_error(relative, error))?;
                let manifest_file = verified
                    .manifest()
                    .files
                    .iter()
                    .find(|file| file.path == relative)
                    .ok_or_else(|| member_missing(relative))?;
                Ok(CurrentInstalledMember {
                    source: InstalledMemberSource::Windows(verified.clone()),
                    relative: relative.to_owned(),
                    path,
                    bytes: manifest_file.bytes,
                    sha256: manifest_file.sha256.clone(),
                })
            };

        Ok(CurrentScreenOcrBundle {
            helper: resolve_win_member(layout.helper)?,
            recipe: resolve_win_member(layout.recipe)?,
            detector: resolve_win_member(layout.detector)?,
            recognizer: resolve_win_member(layout.recognizer)?,
            dictionary: resolve_win_member(layout.dictionary)?,
            script_classifier: resolve_win_member(layout.script_classifier)?,
            runtime_library: resolve_win_member(layout.runtime_library)?,
            runtime_dependency: layout
                .runtime_dependency
                .map(resolve_win_member)
                .transpose()?,
        })
    } else {
        Ok(CurrentScreenOcrBundle {
            helper: resolve_current_member_from_executable(executable, layout.helper)?,
            recipe: resolve_current_member_from_executable(executable, layout.recipe)?,
            detector: resolve_current_member_from_executable(executable, layout.detector)?,
            recognizer: resolve_current_member_from_executable(executable, layout.recognizer)?,
            dictionary: resolve_current_member_from_executable(executable, layout.dictionary)?,
            script_classifier: resolve_current_member_from_executable(
                executable,
                layout.script_classifier,
            )?,
            runtime_library: resolve_current_member_from_executable(
                executable,
                layout.runtime_library,
            )?,
            runtime_dependency: layout
                .runtime_dependency
                .map(|name| resolve_current_member_from_executable(executable, name))
                .transpose()?,
        })
    }
}

pub fn resolve_current_screen_ocr_bundle() -> Result<CurrentScreenOcrBundle, InstalledPayloadRefusal>
{
    let executable =
        std::env::current_exe().map_err(|error| unreadable("current executable", error))?;
    resolve_screen_ocr_bundle_from_executable(
        &executable,
        crate::compiled_target(),
        cfg!(target_env = "gnu"),
    )
}

impl CurrentInstalledMember {
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn relative_path(&self) -> &str {
        &self.relative
    }
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    pub fn revalidate(&self) -> Result<(), InstalledPayloadRefusal> {
        match &self.source {
            InstalledMemberSource::Posix(package) => {
                if package.member(&self.relative)? != self.path {
                    return Err(member_changed(&self.relative));
                }
                Ok(())
            }
            InstalledMemberSource::Windows(payload) => {
                let declared = payload
                    .declared_path(&self.relative)
                    .map_err(|error| map_windows_payload_error(&self.relative, error))?;
                if declared != self.path {
                    return Err(member_changed(&self.relative));
                }
                Ok(())
            }
        }
    }
}

pub fn resolve_current_member(
    relative: &str,
) -> Result<CurrentInstalledMember, InstalledPayloadRefusal> {
    let executable =
        std::env::current_exe().map_err(|error| unreadable("current executable", error))?;
    resolve_current_member_from_executable(&executable, relative)
}

fn resolve_current_member_from_executable(
    executable: &Path,
    relative: &str,
) -> Result<CurrentInstalledMember, InstalledPayloadRefusal> {
    let root = locate_installed_package(executable, host_executable_platform())?;
    let package = InstalledPackage::admit(&root, COMPILED_VERSION, crate::compiled_target())?;
    let path = package.member(relative)?;
    let listed = package
        .files
        .get(relative)
        .ok_or_else(|| member_missing(relative))?;
    let bytes = listed.bytes;
    let sha256 = listed.sha256.clone();
    Ok(CurrentInstalledMember {
        source: InstalledMemberSource::Posix(package),
        relative: relative.to_owned(),
        path,
        bytes,
        sha256,
    })
}

impl Clone for InstalledPackage {
    fn clone(&self) -> Self {
        Self {
            root: self.root.clone(),
            files: self.files.clone(),
            seen: Mutex::new(self.seen.lock().expect("seen lock").clone()),
        }
    }
}

struct LooseHeader {
    product: String,
    version: String,
    target: String,
}

pub fn render_installed_payload(
    root: &Path,
    product: &str,
    version: &str,
    target: &str,
    source_commit: &str,
) -> Result<Vec<u8>, InstalledPayloadRefusal> {
    let mut collected = Vec::new();
    walk_regular(root, root, &mut collected)?;
    collected.sort_by(|left, right| left.0.cmp(&right.0));
    let mut folded = BTreeSet::new();
    for (path, _) in &collected {
        if !folded.insert(path.to_ascii_lowercase()) {
            return Err(unsafe_path(path));
        }
    }
    let files = collected
        .into_iter()
        .map(|(path, bytes)| RenderedFile {
            sha256: sha256_hex(&bytes),
            bytes: bytes.len() as u64,
            path,
        })
        .collect();
    let document = RenderedManifest {
        schema: INSTALLED_PAYLOAD_SCHEMA,
        product,
        version,
        target,
        source_commit,
        files,
    };
    serde_json::to_vec(&document).map_err(|_| manifest_invalid())
}

fn walk_regular(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(String, Vec<u8>)>,
) -> Result<(), InstalledPayloadRefusal> {
    let mut entries = fs::read_dir(dir)
        .map_err(|error| unreadable(&relative_path(root, dir), error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| unreadable(&relative_path(root, dir), error))?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = relative_path(root, &path);
        if relative == INSTALLED_PAYLOAD_MANIFEST || relative == INSTALLED_PAYLOAD_SIGNATURE {
            continue;
        }
        let file_type = entry
            .file_type()
            .map_err(|error| unreadable(&relative, error))?;
        if file_type.is_dir() {
            walk_regular(root, &path, out)?;
            continue;
        }
        if !file_type.is_file() {
            return Err(unsafe_path(&relative));
        }
        let bytes = fs::read(&path).map_err(|error| unreadable(&relative, error))?;
        out.push((relative, bytes));
    }
    Ok(())
}

impl InstalledPackage {
    pub fn admit(
        root: &Path,
        version: &str,
        target: &str,
    ) -> Result<Self, InstalledPayloadRefusal> {
        if matches!(target, "android-arm64-unshipped" | "ios-arm64-unshipped") {
            return Err(refusal(code::WRONG_TARGET, guidance::WRONG_TARGET, None));
        }
        let bytes = read_manifest_bytes(root)?;
        let loose = loose_header(&bytes)?;
        if loose.product != PRODUCT {
            return Err(refusal(code::WRONG_PRODUCT, guidance::WRONG_PRODUCT, None));
        }
        if loose.version != version {
            return Err(InstalledPayloadRefusal {
                code: code::RESTART_TO_FINISH_UPDATE,
                guidance: guidance::RESTART_UPDATE,
                path: None,
                versions: Some(Box::new((version.to_owned(), loose.version))),
                targets: None,
                io: None,
            });
        }
        if loose.target != target {
            return Err(InstalledPayloadRefusal {
                code: code::WRONG_TARGET,
                guidance: guidance::WRONG_TARGET,
                path: None,
                versions: None,
                targets: Some(Box::new((target.to_owned(), loose.target))),
                io: None,
            });
        }
        let parsed: ParsedManifest =
            serde_json::from_slice(&bytes).map_err(|_| manifest_invalid())?;
        if parsed.schema != INSTALLED_PAYLOAD_SCHEMA
            || parsed.product != loose.product
            || parsed.version != loose.version
            || parsed.target != loose.target
        {
            return Err(manifest_invalid());
        }
        let _ = parsed.source_commit;
        validate_listed_paths(&parsed.files)?;
        let files = parsed
            .files
            .into_iter()
            .map(|file| {
                (
                    file.path,
                    ListedFile {
                        bytes: file.bytes,
                        sha256: file.sha256,
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        census(root, &files)?;
        check_listed_members(root, &files)?;
        Ok(Self {
            root: root.to_path_buf(),
            files,
            seen: Mutex::new(BTreeMap::new()),
        })
    }

    pub fn member(&self, path: &str) -> Result<PathBuf, InstalledPayloadRefusal> {
        let listed = self.files.get(path).ok_or_else(|| member_missing(path))?;
        let full = resolve_member(&self.root, path)?;
        let native = check_member_bytes(open_member(&full, path)?, path, listed, true)?;

        let ns_set = namespaces(&self.files);
        let member_ns_root = ns_set.iter().find(|ns| path.starts_with(&format!("{ns}/")));

        if member_ns_root.is_some() || native {
            let prefix = member_ns_root.map(|ns| format!("{ns}/"));
            for (p, l) in &self.files {
                let sibling = match &prefix {
                    Some(prefix) => p.starts_with(prefix),
                    None => ns_set.iter().any(|ns| p.starts_with(&format!("{ns}/"))),
                };
                if p != path && sibling {
                    let f = resolve_member(&self.root, p)?;
                    check_member_bytes(open_member(&f, p)?, p, l, false)?;
                }
            }
        }

        let mut seen = self.seen.lock().expect("installed payload digest record");
        seen.insert(path.to_owned(), listed.sha256.to_ascii_lowercase());
        let _recorded = seen.get(path);
        Ok(full)
    }
}

pub fn verify_installed_package(
    root: &Path,
    version: &str,
    target: &str,
) -> Result<(), InstalledPayloadRefusal> {
    let package = InstalledPackage::admit(root, version, target)?;
    for path in package.files.keys() {
        package.member(path)?;
    }
    Ok(())
}

pub fn bin_parent_root(executable: &Path) -> Option<PathBuf> {
    let bin = executable.parent()?;
    if bin.file_name() != Some(std::ffi::OsStr::new("bin")) {
        return None;
    }
    bin.parent().map(Path::to_path_buf)
}

pub fn package_root_from_executable_path(
    path: &Path,
    platform: ExecutablePlatform,
) -> Result<PathBuf, InstalledPayloadRefusal> {
    match platform {
        ExecutablePlatform::Linux => bin_parent_root(path).ok_or_else(|| unsupported(path)),
        ExecutablePlatform::Macos => match path.canonicalize() {
            Ok(canonical) => bin_parent_root(&canonical).ok_or_else(|| unsupported(path)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Err(manifest_missing(path.display().to_string(), true))
            }
            Err(error) => Err(unreadable(&path.display().to_string(), error)),
        },
        ExecutablePlatform::Windows => windows_package_root(path),
    }
}

pub fn locate_installed_package(
    executable: &Path,
    platform: ExecutablePlatform,
) -> Result<PathBuf, InstalledPayloadRefusal> {
    let root = package_root_from_executable_path(executable, platform)?;
    let manifest = root.join(INSTALLED_PAYLOAD_MANIFEST);
    match fs::symlink_metadata(&manifest) {
        Ok(meta) if meta.file_type().is_symlink() => Err(unsafe_path(INSTALLED_PAYLOAD_MANIFEST)),
        Ok(_) => Ok(root),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(manifest_missing(
            executable.display().to_string(),
            deleted_executable(executable),
        )),
        Err(error) => Err(unreadable(INSTALLED_PAYLOAD_MANIFEST, error)),
    }
}

fn windows_package_root(path: &Path) -> Result<PathBuf, InstalledPayloadRefusal> {
    let Some(text) = path.to_str() else {
        return Err(unsupported(path));
    };
    let mut parts = text.split('\\').collect::<Vec<_>>();
    if parts.last() == Some(&"") {
        parts.pop();
    }
    if parts.len() < 2 || parts[parts.len() - 2] != "bin" {
        return Err(unsupported(path));
    }
    let root = parts[..parts.len() - 2].join("\\");
    if root.is_empty() {
        return Err(unsupported(path));
    }
    Ok(PathBuf::from(root))
}

fn deleted_executable(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(DELETED_SUFFIX))
}

fn loose_header(bytes: &[u8]) -> Result<LooseHeader, InstalledPayloadRefusal> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| manifest_invalid())?;
    let Some(object) = value.as_object() else {
        return Err(manifest_invalid());
    };
    let product = object
        .get("product")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(manifest_invalid)?;
    let version = object
        .get("version")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(manifest_invalid)?;
    let target = object
        .get("target")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(manifest_invalid)?;
    Ok(LooseHeader {
        product: product.to_owned(),
        version: version.to_owned(),
        target: target.to_owned(),
    })
}

fn validate_listed_paths(files: &[ParsedFile]) -> Result<(), InstalledPayloadRefusal> {
    let mut previous = "";
    let mut folded = BTreeSet::new();
    for file in files {
        validate_relative(&file.path)?;
        if file.path.as_str() <= previous {
            return Err(unsafe_path(&file.path));
        }
        previous = &file.path;
        if !folded.insert(file.path.to_ascii_lowercase()) {
            return Err(unsafe_path(&file.path));
        }
        if !is_sha256(&file.sha256) {
            return Err(manifest_invalid());
        }
    }
    Ok(())
}

pub fn validate_relative(path: &str) -> Result<(), InstalledPayloadRefusal> {
    if path.is_empty()
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.contains('\\')
        || path.contains('\0')
        || path.as_bytes().get(1) == Some(&b':')
    {
        return Err(unsafe_path(path));
    }
    if path
        .split('/')
        .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(unsafe_path(path));
    }
    Ok(())
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn census(
    root: &Path,
    files: &BTreeMap<String, ListedFile>,
) -> Result<(), InstalledPayloadRefusal> {
    let listed = files.keys().cloned().collect::<BTreeSet<_>>();
    for namespace in namespaces(files) {
        let Some(dir) = resolve_directory(root, &namespace)? else {
            continue;
        };
        census_directory(root, &dir, &listed)?;
    }
    Ok(())
}

fn namespaces(files: &BTreeMap<String, ListedFile>) -> BTreeSet<String> {
    let mut names = BTreeSet::from(["share/solstone-journal".to_owned()]);
    for path in files.keys() {
        let Some(rest) = path.strip_prefix("lib/") else {
            continue;
        };
        let Some((dir, _)) = rest.split_once('/') else {
            continue;
        };
        if dir == "solstone_journal_models" || dir.starts_with("solstone-") {
            names.insert(format!("lib/{dir}"));
        }
    }
    names
}

fn in_namespace(path: &str, files: &BTreeMap<String, ListedFile>) -> bool {
    namespaces(files)
        .iter()
        .any(|namespace| path.starts_with(&format!("{namespace}/")))
}

fn census_directory(
    root: &Path,
    dir: &Path,
    listed: &BTreeSet<String>,
) -> Result<(), InstalledPayloadRefusal> {
    let mut entries = fs::read_dir(dir)
        .map_err(|error| unreadable(&relative_path(root, dir), error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| unreadable(&relative_path(root, dir), error))?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = relative_path(root, &path);
        if relative == INSTALLED_PAYLOAD_MANIFEST || relative == INSTALLED_PAYLOAD_SIGNATURE {
            continue;
        }
        let file_type = entry
            .file_type()
            .map_err(|error| unreadable(&relative, error))?;
        if file_type.is_dir() {
            census_directory(root, &path, listed)?;
            continue;
        }
        if !file_type.is_file() {
            return Err(unsafe_path(&relative));
        }
        if !listed.contains(&relative) {
            return Err(unexpected_file(&relative));
        }
    }
    Ok(())
}

fn check_listed_members(
    root: &Path,
    files: &BTreeMap<String, ListedFile>,
) -> Result<(), InstalledPayloadRefusal> {
    for (path, listed) in files {
        let namespaced = in_namespace(path, files);
        if !namespaced && !path.starts_with("bin/") {
            continue;
        }
        let full = resolve_member(root, path)?;
        if !namespaced {
            continue;
        }
        // Admission needs an open, readable file of the listed length.
        // Each use still checks the contents from a fresh handle.
        let file = open_member(&full, path)?;
        if file.metadata().map_err(|e| map_read_error(path, e))?.len() != listed.bytes {
            return Err(member_changed(path));
        }
    }
    Ok(())
}

fn resolve_directory(
    root: &Path,
    relative: &str,
) -> Result<Option<PathBuf>, InstalledPayloadRefusal> {
    let mut current = root.to_path_buf();
    for part in relative.split('/') {
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(meta) => {
                let file_type = meta.file_type();
                if file_type.is_symlink() || !file_type.is_dir() {
                    return Err(unsafe_path(relative));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(unreadable(relative, error)),
        }
    }
    Ok(Some(current))
}

pub fn resolve_member(root: &Path, relative: &str) -> Result<PathBuf, InstalledPayloadRefusal> {
    validate_relative(relative)?;
    let mut current = root.to_path_buf();
    let parts = relative.split('/').collect::<Vec<_>>();
    for (index, part) in parts.iter().enumerate() {
        current.push(part);
        let last = index + 1 == parts.len();
        match fs::symlink_metadata(&current) {
            Ok(meta) => {
                let file_type = meta.file_type();
                if file_type.is_symlink() {
                    return Err(unsafe_path(relative));
                }
                if last {
                    if !file_type.is_file() {
                        return Err(unsafe_path(relative));
                    }
                } else if !file_type.is_dir() {
                    return Err(unsafe_path(relative));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(member_missing(relative));
            }
            Err(error) => return Err(unreadable(relative, error)),
        }
    }
    Ok(current)
}

fn read_manifest_bytes(root: &Path) -> Result<Vec<u8>, InstalledPayloadRefusal> {
    let mut current = root.to_path_buf();
    let parts = INSTALLED_PAYLOAD_MANIFEST.split('/').collect::<Vec<_>>();
    for (index, part) in parts.iter().enumerate() {
        current.push(part);
        let last = index + 1 == parts.len();
        match fs::symlink_metadata(&current) {
            Ok(meta) => {
                let file_type = meta.file_type();
                if file_type.is_symlink() {
                    return Err(unsafe_path(INSTALLED_PAYLOAD_MANIFEST));
                }
                if last {
                    if !file_type.is_file() {
                        return Err(unsafe_path(INSTALLED_PAYLOAD_MANIFEST));
                    }
                } else if !file_type.is_dir() {
                    return Err(unsafe_path(INSTALLED_PAYLOAD_MANIFEST));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(manifest_missing(INSTALLED_PAYLOAD_MANIFEST, false));
            }
            Err(error) => return Err(unreadable(INSTALLED_PAYLOAD_MANIFEST, error)),
        }
    }
    match fs::read(&current) {
        Ok(bytes) => Ok(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Err(manifest_missing(INSTALLED_PAYLOAD_MANIFEST, false))
        }
        Err(error) => Err(unreadable(INSTALLED_PAYLOAD_MANIFEST, error)),
    }
}

fn open_member(path: &Path, relative: &str) -> Result<fs::File, InstalledPayloadRefusal> {
    fs::File::open(path).map_err(|error| map_read_error(relative, error))
}

/// Classify and verify from the same handle, without keeping an executable
/// or model in memory. All supported native formats have a four-byte magic.
fn check_member_bytes(
    mut reader: impl Read,
    path: &str,
    listed: &ListedFile,
    requested: bool,
) -> Result<bool, InstalledPayloadRefusal> {
    let read_error = |e| map_read_error(path, e);
    let mut header = Vec::with_capacity(4);
    reader
        .by_ref()
        .take(4)
        .read_to_end(&mut header)
        .map_err(read_error)?;
    let native = is_native(&header);
    if requested || native {
        let mut hash = Sha256::new();
        hash.update(&header);
        let len = header.len() as u64 + io::copy(&mut reader, &mut hash).map_err(read_error)?;
        if len != listed.bytes
            || !format!("{:x}", hash.finalize()).eq_ignore_ascii_case(&listed.sha256)
        {
            return Err(member_changed(path));
        }
    } else {
        // Unrequested data files still have to be readable to the end.
        io::copy(&mut reader, &mut io::sink()).map_err(read_error)?;
    }
    Ok(native)
}

pub fn read_member(path: &Path, relative: &str) -> Result<Vec<u8>, InstalledPayloadRefusal> {
    let mut file = open_member(path, relative)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| map_read_error(relative, error))?;
    Ok(bytes)
}

fn map_read_error(relative: &str, error: io::Error) -> InstalledPayloadRefusal {
    if error.kind() == io::ErrorKind::NotFound {
        member_missing(relative)
    } else {
        unreadable(relative, error)
    }
}

pub fn digest_matches(bytes: &[u8], expected_len: u64, expected_sha: &str) -> bool {
    bytes.len() as u64 == expected_len && sha256_hex(bytes).eq_ignore_ascii_case(expected_sha)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn is_native(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x7fELF") || looks_like_macho(bytes)
}

fn looks_like_macho(bytes: &[u8]) -> bool {
    let Some(magic) = bytes.get(..4) else {
        return false;
    };
    let magics = [
        0xfeed_facfu32.to_le_bytes(),
        0xcffa_edfeu32.to_le_bytes(),
        0xcafe_babeu32.to_be_bytes(),
        0xcafe_babfu32.to_be_bytes(),
    ];
    magics.iter().any(|expected| expected.as_slice() == magic)
}

fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use std::fs;
    #[cfg(unix)]
    use std::io;
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use super::{
        COMPILED_VERSION, ExecutablePlatform, INSTALLED_PAYLOAD_MANIFEST,
        INSTALLED_PAYLOAD_SIGNATURE, InstalledPackage, PRODUCT, TARGET_LINUX_AARCH64,
        TARGET_LINUX_X86_64, locate_installed_package, package_root_from_executable_path,
        render_installed_payload, verify_installed_package,
    };
    use crate::{code, guidance};

    fn scratch() -> tempfile::TempDir {
        tempfile::tempdir().expect("temp dir")
    }

    fn write_file(root: &Path, relative: &str, bytes: &[u8]) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("parents");
        fs::write(&path, bytes).expect("write");
    }

    #[cfg(unix)]
    fn screen_ocr_tree(root: &Path, include_runtime_dependency: bool) -> PathBuf {
        write_file(root, "bin/solstone-core", &elf(b"probe"));
        write_file(root, "bin/solstone-screen-ocr-helper", b"helper executable");
        write_file(root, "lib/solstone-screen-ocr/recipe.toml", b"recipe");
        write_file(
            root,
            "lib/solstone-screen-ocr/models/detector.onnx",
            b"detector",
        );
        write_file(
            root,
            "lib/solstone-screen-ocr/models/recognizer.onnx",
            b"recognizer",
        );
        write_file(
            root,
            "lib/solstone-screen-ocr/models/dictionary.txt",
            b"dictionary\n",
        );
        write_file(
            root,
            "lib/solstone-screen-ocr/models/script_classifier.onnx",
            b"script-classifier",
        );
        #[cfg(target_os = "linux")]
        let runtime = "libonnxruntime.so.1.31.0";
        #[cfg(target_os = "macos")]
        let runtime = "libonnxruntime.1.31.0.dylib";
        #[cfg(target_os = "windows")]
        let runtime = "onnxruntime.dll";
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        let dependency = Some(if cfg!(target_os = "windows") {
            "onnxruntime_providers_shared.dll"
        } else {
            "libonnxruntime_providers_shared.so"
        });
        #[cfg(target_os = "macos")]
        let dependency: Option<&str> = None;
        write_file(
            root,
            &format!("lib/solstone-screen-ocr/runtime/{runtime}"),
            b"runtime library",
        );
        if include_runtime_dependency && let Some(dependency) = dependency {
            write_file(
                root,
                &format!("lib/solstone-screen-ocr/runtime/{dependency}"),
                b"runtime dependency",
            );
        }
        root.join("bin/solstone-core")
    }

    fn seal(root: &Path, version: &str, target: &str) -> Vec<u8> {
        let bytes =
            render_installed_payload(root, PRODUCT, version, target, "aaa").expect("render");
        write_file(root, INSTALLED_PAYLOAD_MANIFEST, &bytes);
        bytes
    }

    #[test]
    fn mobile_compile_targets_cannot_admit_installed_payloads() {
        let root = scratch();
        write_file(root.path(), "bin/journal", b"journal");
        for target in ["android-arm64-unshipped", "ios-arm64-unshipped"] {
            assert!(super::canonical_target(target).is_none());
            seal(root.path(), COMPILED_VERSION, target);
            let error = InstalledPackage::admit(root.path(), COMPILED_VERSION, target)
                .expect_err("unshipped target cannot admit even a matching manifest");
            assert_eq!(error.code, code::WRONG_TARGET);
        }
    }

    fn admit(
        root: &Path,
        version: &str,
        target: &str,
    ) -> Result<InstalledPackage, super::InstalledPayloadRefusal> {
        InstalledPackage::admit(root, version, target)
    }

    fn elf(body: &[u8]) -> Vec<u8> {
        let mut bytes = b"\x7fELF".to_vec();
        bytes.extend_from_slice(body);
        bytes
    }

    #[cfg(unix)]
    #[test]
    fn current_member_retains_final_manifest_digest_and_refuses_changed_bytes() {
        let directory = scratch();
        let root = directory.path();
        write_file(root, "bin/solstone-core", &elf(b"probe"));
        let relative = "lib/solstone-restic/restic";
        let unsigned = elf(b"before signing");
        let final_bytes = elf(b"after signing!");
        write_file(root, relative, &final_bytes);
        seal(root, COMPILED_VERSION, crate::compiled_target());
        let member = super::resolve_current_member_from_executable(
            &root.join("bin/solstone-core"),
            relative,
        )
        .unwrap();
        assert_eq!(member.bytes(), final_bytes.len() as u64);
        assert_eq!(member.sha256(), super::sha256_hex(&final_bytes));
        assert_ne!(member.sha256(), super::sha256_hex(&unsigned));
        member.revalidate().unwrap();
        write_file(root, relative, &unsigned);
        assert_eq!(member.revalidate().unwrap_err().code, code::MEMBER_CHANGED);
    }

    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "aarch64")
    ))]
    #[test]
    fn current_screen_ocr_resolver_uses_exact_installed_members() {
        let directory = scratch();
        let root = directory.path();
        let executable = screen_ocr_tree(root, true);
        seal(root, COMPILED_VERSION, crate::compiled_target());

        let bundle = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .expect("complete installed helper bundle");
        assert_eq!(
            bundle.helper.relative_path(),
            "bin/solstone-screen-ocr-helper"
        );
        assert_eq!(
            bundle.recipe.relative_path(),
            "lib/solstone-screen-ocr/recipe.toml"
        );
        assert_eq!(
            bundle.detector.relative_path(),
            "lib/solstone-screen-ocr/models/detector.onnx"
        );
        assert_eq!(
            bundle.recognizer.relative_path(),
            "lib/solstone-screen-ocr/models/recognizer.onnx"
        );
        assert_eq!(
            bundle.dictionary.relative_path(),
            "lib/solstone-screen-ocr/models/dictionary.txt"
        );
        assert_eq!(
            bundle.script_classifier.relative_path(),
            "lib/solstone-screen-ocr/models/script_classifier.onnx"
        );
        #[cfg(target_os = "linux")]
        assert_eq!(
            bundle.runtime_library.relative_path(),
            "lib/solstone-screen-ocr/runtime/libonnxruntime.so.1.31.0"
        );
        #[cfg(target_os = "linux")]
        assert_eq!(
            bundle
                .runtime_dependency
                .as_ref()
                .expect("linux runtime dependency")
                .relative_path(),
            "lib/solstone-screen-ocr/runtime/libonnxruntime_providers_shared.so"
        );
        #[cfg(target_os = "macos")]
        assert_eq!(
            bundle.runtime_library.relative_path(),
            "lib/solstone-screen-ocr/runtime/libonnxruntime.1.31.0.dylib"
        );
        if let Some(dependency) = bundle.runtime_dependency.as_ref() {
            assert!(
                dependency
                    .relative_path()
                    .starts_with("lib/solstone-screen-ocr/runtime/")
            );
        }
    }

    // The shipped Linux `solstone-core` is static musl, while the package's
    // OCR helper and runtime are glibc. The caller's libc must not refuse the
    // bundle, and must not loosen the member checks either.
    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64")
    ))]
    #[test]
    fn musl_linux_caller_resolves_installed_screen_ocr_bundle() {
        let directory = scratch();
        let root = directory.path();
        let executable = screen_ocr_tree(root, true);
        seal(root, COMPILED_VERSION, crate::compiled_target());

        let musl = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            false,
        )
        .expect("a musl caller resolves the installed glibc helper bundle");
        let gnu = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            true,
        )
        .unwrap();
        assert_eq!(musl.helper.path(), gnu.helper.path());
        assert_eq!(musl.helper.sha256(), gnu.helper.sha256());
        assert_eq!(musl.runtime_library.sha256(), gnu.runtime_library.sha256());
        assert_eq!(
            musl.runtime_dependency
                .as_ref()
                .expect("linux runtime dependency")
                .relative_path(),
            "lib/solstone-screen-ocr/runtime/libonnxruntime_providers_shared.so"
        );

        write_file(
            root,
            "lib/solstone-screen-ocr/models/recognizer.onnx",
            b"tampered!!",
        );
        let changed = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            false,
        )
        .expect_err("a musl caller still refuses a changed member");
        assert_eq!(changed.code, code::MEMBER_CHANGED);
    }

    #[test]
    fn screen_ocr_runtime_admission_matches_qualified_targets_only() {
        for (target, target_uses_gnu, expected_helper, expected_runtime) in [
            (
                TARGET_LINUX_X86_64,
                true,
                "bin/solstone-screen-ocr-helper",
                "lib/solstone-screen-ocr/runtime/libonnxruntime.so.1.31.0",
            ),
            (
                crate::TARGET_LINUX_AARCH64,
                true,
                "bin/solstone-screen-ocr-helper",
                "lib/solstone-screen-ocr/runtime/libonnxruntime.so.1.31.0",
            ),
            // A static musl caller still admits the package's glibc helper.
            (
                TARGET_LINUX_X86_64,
                false,
                "bin/solstone-screen-ocr-helper",
                "lib/solstone-screen-ocr/runtime/libonnxruntime.so.1.31.0",
            ),
            (
                crate::TARGET_LINUX_AARCH64,
                false,
                "bin/solstone-screen-ocr-helper",
                "lib/solstone-screen-ocr/runtime/libonnxruntime.so.1.31.0",
            ),
            (
                crate::TARGET_MACOS_ARM64,
                false,
                "bin/solstone-screen-ocr-helper",
                "lib/solstone-screen-ocr/runtime/libonnxruntime.1.31.0.dylib",
            ),
            (
                crate::TARGET_WINDOWS_X86_64,
                false,
                "lib/solstone-native/solstone-screen-ocr-helper.exe",
                "lib/solstone-native/solstone-screen-ocr-onnxruntime.dll",
            ),
            (
                crate::TARGET_WINDOWS_X86_64,
                true,
                "lib/solstone-native/solstone-screen-ocr-helper.exe",
                "lib/solstone-native/solstone-screen-ocr-onnxruntime.dll",
            ),
            (
                crate::TARGET_WINDOWS_AARCH64,
                false,
                "lib/solstone-native/solstone-screen-ocr-helper.exe",
                "lib/solstone-native/solstone-screen-ocr-onnxruntime.dll",
            ),
        ] {
            let layout = crate::screen_ocr_layout::admit_screen_ocr(target, target_uses_gnu)
                .expect("qualified target must admit layout");
            assert_eq!(layout.helper, expected_helper);
            assert_eq!(layout.runtime_library, expected_runtime);
        }

        for (target, target_uses_gnu) in [
            (crate::TARGET_MACOS_ARM64, true),
            ("android-arm64-unshipped", false),
            ("ios-arm64-unshipped", false),
            ("other-target", false),
            ("other-target", true),
        ] {
            assert!(
                crate::screen_ocr_layout::admit_screen_ocr(target, target_uses_gnu).is_none(),
                "unqualified target must return None"
            );
            let dummy = Path::new("dummy/path");
            let error =
                super::resolve_screen_ocr_bundle_from_executable(dummy, target, target_uses_gnu)
                    .expect_err("unqualified target must return refusal before any lookup");
            assert_eq!(error.code, code::SCREEN_OCR_UNQUALIFIED);
        }
    }

    // The installed-bundle tests above and below need a host whose target is
    // admitted for screen OCR; any other unix host must refuse before lookup.
    #[cfg(all(
        unix,
        not(any(
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "linux", target_arch = "aarch64"),
            all(target_os = "macos", target_arch = "aarch64")
        ))
    ))]
    #[test]
    fn current_screen_ocr_resolver_refuses_unadmitted_host_target() {
        let directory = scratch();
        let root = directory.path();
        let executable = screen_ocr_tree(root, true);
        seal(root, COMPILED_VERSION, crate::compiled_target());

        let error = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .expect_err("screen OCR is not admitted on this host target");
        assert_eq!(error.code, code::SCREEN_OCR_UNQUALIFIED);
    }

    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64")
    ))]
    #[test]
    fn current_screen_ocr_resolver_rejects_missing_private_runtime_dependency() {
        let missing_dir = scratch();
        let missing_executable = screen_ocr_tree(missing_dir.path(), false);
        seal(
            missing_dir.path(),
            COMPILED_VERSION,
            crate::compiled_target(),
        );
        let missing = super::resolve_screen_ocr_bundle_from_executable(
            &missing_executable,
            crate::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .expect_err("missing private runtime dependency");
        assert_eq!(missing.code, code::MEMBER_MISSING);
    }

    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "aarch64")
    ))]
    #[test]
    fn current_screen_ocr_resolver_rejects_changed_model_member() {
        let changed_dir = scratch();
        let changed_executable = screen_ocr_tree(changed_dir.path(), true);
        seal(
            changed_dir.path(),
            COMPILED_VERSION,
            crate::compiled_target(),
        );
        write_file(
            changed_dir.path(),
            "lib/solstone-screen-ocr/models/detector.onnx",
            b"tampered",
        );
        let changed = super::resolve_screen_ocr_bundle_from_executable(
            &changed_executable,
            crate::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .expect_err("same-sized changed model");
        assert_eq!(changed.code, code::MEMBER_CHANGED);
    }

    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "aarch64")
    ))]
    #[test]
    fn current_screen_ocr_resolver_rejects_bundle_path_escape() {
        let directory = scratch();
        let root = directory.path();
        let executable = screen_ocr_tree(root, true);
        seal(root, COMPILED_VERSION, crate::compiled_target());

        let models = root.join("lib/solstone-screen-ocr/models");
        fs::remove_file(models.join("detector.onnx")).unwrap();
        fs::remove_file(models.join("recognizer.onnx")).unwrap();
        fs::remove_file(models.join("dictionary.txt")).unwrap();
        fs::remove_file(models.join("script_classifier.onnx")).unwrap();
        fs::remove_dir(&models).unwrap();
        let outside = directory.path().join("outside-models");
        fs::create_dir(&outside).unwrap();
        write_file(&outside, "detector.onnx", b"detector");
        write_file(&outside, "recognizer.onnx", b"recognizer");
        write_file(&outside, "dictionary.txt", b"dictionary\n");
        write_file(&outside, "script_classifier.onnx", b"script-classifier");
        std::os::unix::fs::symlink(&outside, &models).unwrap();

        let error = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .expect_err("symlink escape from private bundle");
        assert_eq!(error.code, code::UNSAFE_PATH);
    }

    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "aarch64")
    ))]
    #[test]
    fn current_screen_ocr_resolver_rejects_missing_tampered_or_symlinked_script_classifier() {
        let dir = scratch();
        let root = dir.path();
        let executable = screen_ocr_tree(root, true);
        seal(root, COMPILED_VERSION, crate::compiled_target());
        let sc = root.join("lib/solstone-screen-ocr/models/script_classifier.onnx");

        // Same-size tamper
        fs::write(&sc, b"SCRIPT-CLASSIFIER").unwrap();
        let changed = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .expect_err("tampered script_classifier.onnx must fail");
        assert_eq!(changed.code, code::MEMBER_CHANGED);

        // Missing member
        fs::remove_file(&sc).unwrap();
        let missing = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .expect_err("missing script_classifier.onnx must fail");
        assert_eq!(missing.code, code::MEMBER_MISSING);

        // Symlinked member
        std::os::unix::fs::symlink(root.join("lib/solstone-screen-ocr/recipe.toml"), &sc).unwrap();
        let symlinked = super::resolve_screen_ocr_bundle_from_executable(
            &executable,
            crate::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .expect_err("symlinked script_classifier.onnx must fail");
        assert_eq!(symlinked.code, code::UNSAFE_PATH);
    }

    #[cfg(all(test, feature = "full-tests", feature = "test-fixture-pin"))]
    #[test]
    fn signed_windows_fixture_resolves_layout_and_refuses_corruption() {
        use crate::pin::install_test_fixture_pin;
        use crate::sha256_hex;
        use crate::windows_payload::{
            WINDOWS_PAYLOAD_MANIFEST, WINDOWS_PAYLOAD_SIGNATURE,
            render_windows_payload_manifest_for_architecture,
        };
        use minisign::KeyPair;
        use std::io::Cursor;

        const COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        const LOCK: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

        for architecture in crate::WindowsArchitecture::ALL {
            let target = architecture.target_id();
            let root = tempfile::tempdir().expect("tempdir");
            let write_p = |rel: &str, content: &[u8]| {
                let p = root.path().join(rel);
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(p, content).unwrap();
            };

            let layout = crate::screen_ocr_layout::screen_ocr_layout(target).unwrap();
            write_p(layout.helper, b"fake helper");
            write_p(layout.recipe, b"fake recipe");
            write_p(layout.detector, b"fake detector");
            write_p(layout.recognizer, b"fake recognizer");
            write_p(layout.dictionary, b"fake dictionary");
            write_p(layout.script_classifier, b"fake classifier");
            write_p(layout.runtime_library, b"fake runtime");
            write_p(layout.runtime_dependency.unwrap(), b"fake dependency");
            write_p("bin/solstone-core.exe", b"fake core exe");

            let manifest = render_windows_payload_manifest_for_architecture(
                root.path(),
                COMMIT,
                LOCK,
                architecture,
            )
            .expect("render");
            let KeyPair { pk, sk } = crate::pin::test_fixture_keypair();
            let pin_dir = tempfile::tempdir().expect("pin dir");
            let pin = pin_dir.path().join("pin.pub");
            fs::write(&pin, pk.to_box().expect("public box").to_bytes()).expect("pin");
            install_test_fixture_pin(&pin).expect("install pin");
            let signature = minisign::sign(
                Some(pk),
                sk,
                Cursor::new(manifest.as_slice()),
                None,
                Some("fixture payload manifest"),
            )
            .expect("sign");
            let manifest_path = root.path().join(WINDOWS_PAYLOAD_MANIFEST);
            fs::create_dir_all(manifest_path.parent().expect("parent")).expect("provenance");
            fs::write(&manifest_path, manifest).expect("manifest");
            fs::write(
                root.path().join(WINDOWS_PAYLOAD_SIGNATURE),
                signature.into_string(),
            )
            .expect("signature");

            // Executable path text must contain \bin\ so windows_package_root splits on backslash
            let exe_str = format!("{}\\bin\\solstone-core.exe", root.path().display());
            let exe_path = PathBuf::from(&exe_str);

            // 1. Success case: resolves bundle
            let bundle = super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                .expect("resolve windows screen ocr bundle");
            let foreign = crate::WindowsArchitecture::ALL
                .into_iter()
                .find(|other| *other != architecture)
                .unwrap();
            assert_eq!(
                super::resolve_screen_ocr_bundle_from_executable(
                    &exe_path,
                    foreign.target_id(),
                    false
                )
                .unwrap_err()
                .code,
                code::MANIFEST_INVALID
            );
            assert_eq!(bundle.helper.relative_path(), layout.helper);
            assert_eq!(bundle.recipe.relative_path(), layout.recipe);
            assert_eq!(bundle.detector.relative_path(), layout.detector);
            assert_eq!(bundle.recognizer.relative_path(), layout.recognizer);
            assert_eq!(bundle.dictionary.relative_path(), layout.dictionary);
            assert_eq!(
                bundle.script_classifier.relative_path(),
                layout.script_classifier
            );
            assert_eq!(
                bundle.runtime_library.relative_path(),
                layout.runtime_library
            );
            assert_eq!(
                bundle
                    .runtime_dependency
                    .as_ref()
                    .map(|d| d.relative_path()),
                layout.runtime_dependency
            );
            assert_eq!(bundle.helper.sha256(), sha256_hex(b"fake helper"));
            assert_eq!(bundle.runtime_library.sha256(), sha256_hex(b"fake runtime"));
            bundle.helper.revalidate().expect("revalidate helper");

            // 2. Changed bytes
            fs::write(root.path().join(layout.recipe), b"tampered").unwrap();
            let err = super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                .expect_err("changed bytes");
            assert_eq!(err.code, code::MEMBER_CHANGED);
            fs::write(root.path().join(layout.recipe), b"fake recipe").unwrap();

            // 3. Missing member (detector and script_classifier)
            fs::remove_file(root.path().join(layout.detector)).unwrap();
            let err = super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                .expect_err("missing member");
            assert_eq!(err.code, code::MEMBER_MISSING);
            write_p(layout.detector, b"fake detector");

            fs::write(
                root.path().join(layout.script_classifier),
                b"FAKE CLASSIFIER",
            )
            .unwrap();
            let err = super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                .expect_err("tampered script_classifier");
            assert_eq!(err.code, code::MEMBER_CHANGED);
            fs::remove_file(root.path().join(layout.script_classifier)).unwrap();
            let err = super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                .expect_err("missing script_classifier");
            assert_eq!(err.code, code::MEMBER_MISSING);
            #[cfg(unix)]
            {
                use std::os::unix::fs::symlink;
                symlink(
                    root.path().join(layout.recipe),
                    root.path().join(layout.script_classifier),
                )
                .unwrap();
                let err =
                    super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                        .expect_err("symlinked script_classifier");
                assert_eq!(err.code, code::UNSAFE_PATH);
                fs::remove_file(root.path().join(layout.script_classifier)).unwrap();
            }
            write_p(layout.script_classifier, b"fake classifier");

            // 4. Invalid signature
            let sig_path = root.path().join(WINDOWS_PAYLOAD_SIGNATURE);
            let orig_sig = fs::read_to_string(&sig_path).unwrap();
            fs::write(&sig_path, b"invalid signature").unwrap();
            let err = super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                .expect_err("invalid signature");
            assert_eq!(err.code, code::MANIFEST_INVALID);
            fs::write(&sig_path, orig_sig).unwrap();

            // 5. Unsafe path (reparse or symlink on unix)
            #[cfg(unix)]
            {
                use std::os::unix::fs::symlink;
                fs::remove_file(root.path().join(layout.dictionary)).unwrap();
                symlink(
                    root.path().join(layout.recipe),
                    root.path().join(layout.dictionary),
                )
                .unwrap();
                let err =
                    super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                        .expect_err("symlink / unsafe path");
                assert_eq!(err.code, code::UNSAFE_PATH);
                fs::remove_file(root.path().join(layout.dictionary)).unwrap();
                write_p(layout.dictionary, b"fake dictionary");
            }

            // 6. A file the signature did not verify (unexpected file)
            write_p("lib/solstone-native/unmanifested.dll", b"untracked");
            let err = super::resolve_screen_ocr_bundle_from_executable(&exe_path, target, false)
                .expect_err("unexpected member");
            assert_eq!(err.code, code::UNEXPECTED_FILE);
            fs::remove_file(root.path().join("lib/solstone-native/unmanifested.dll")).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn current_member_requires_running_package_location_and_exact_member() {
        let directory = scratch();
        let root = directory.path();
        write_file(root, "bin/solstone-core", &elf(b"probe"));
        write_file(root, "lib/solstone-restic/restic", &elf(b"restic"));
        seal(root, COMPILED_VERSION, crate::compiled_target());
        assert!(
            super::resolve_current_member_from_executable(
                &root.join("outside/probe"),
                "lib/solstone-restic/restic"
            )
            .is_err()
        );
        assert!(
            super::resolve_current_member_from_executable(
                &root.join("bin/solstone-core"),
                "lib/other/restic"
            )
            .is_err()
        );
    }

    fn macho(body: &[u8]) -> Vec<u8> {
        let mut bytes = 0xfeed_facfu32.to_le_bytes().to_vec();
        bytes.extend_from_slice(body);
        bytes
    }

    fn base_tree(root: &Path) {
        write_file(root, "bin/solstone", b"core-bin");
        write_file(root, "lib/solstone-demo/model.bin", b"model-bytes");
        write_file(root, "share/LICENSE", b"license-text");
    }

    #[test]
    fn render_is_deterministic_and_omits_reserved_names() {
        let tmp = scratch();
        let root = tmp.path();
        write_file(root, "bin/z", b"z");
        write_file(root, "bin/a", b"a");
        write_file(root, INSTALLED_PAYLOAD_MANIFEST, b"stale");
        write_file(root, INSTALLED_PAYLOAD_SIGNATURE, b"not-a-signature");
        let first =
            render_installed_payload(root, PRODUCT, COMPILED_VERSION, TARGET_LINUX_X86_64, "aaa")
                .expect("first");
        let second =
            render_installed_payload(root, PRODUCT, COMPILED_VERSION, TARGET_LINUX_X86_64, "aaa")
                .expect("second");
        assert_eq!(first, second);
        let text = std::str::from_utf8(&first).expect("utf8");
        assert!(text.starts_with("{\"schema\":\"solstone.installed-payload.v1\""));
        assert!(text.contains("{\"path\":\"bin/a\",\"bytes\":1,\"sha256\":"));
        assert!(!text.contains("installed-payload.json"));
        assert!(
            text.find("\"path\":\"bin/a\"").unwrap() < text.find("\"path\":\"bin/z\"").unwrap()
        );
    }

    #[cfg(unix)]
    #[test]
    fn render_refuses_symlink_and_fifo_and_case_collision() {
        let tmp = scratch();
        let root = tmp.path();
        write_file(root, "bin/solstone", b"core");
        std::os::unix::fs::symlink("solstone", root.join("bin/link")).expect("symlink");
        let error = render_installed_payload(root, PRODUCT, "1", TARGET_LINUX_X86_64, "aaa")
            .expect_err("symlink");
        assert_eq!(error.code, code::UNSAFE_PATH);
        assert_eq!(error.guidance, guidance::UNSAFE_PATH);
        fs::remove_file(root.join("bin/link")).expect("remove link");

        nix::unistd::mkfifo(
            &root.join("bin/pipe"),
            nix::sys::stat::Mode::S_IRUSR | nix::sys::stat::Mode::S_IWUSR,
        )
        .expect("fifo");
        let error = render_installed_payload(root, PRODUCT, "1", TARGET_LINUX_X86_64, "aaa")
            .expect_err("fifo");
        assert_eq!(error.code, code::UNSAFE_PATH);
        fs::remove_file(root.join("bin/pipe")).expect("remove fifo");

        // A case-insensitive volume stores one file for these two names, so
        // the collision is asserted where the two writes stay distinct.
        #[cfg(target_os = "linux")]
        {
            write_file(root, "share/Readme", b"A");
            write_file(root, "share/readme", b"B");
            let error = render_installed_payload(root, PRODUCT, "1", TARGET_LINUX_X86_64, "aaa")
                .expect_err("case");
            assert_eq!(error.code, code::UNSAFE_PATH);
        }
    }

    #[test]
    fn discovery_names_the_package_root_shapes() {
        let versioned = Path::new("/tmp/example/versions/2.0.37-linux-x86_64/bin/solstone");
        assert_eq!(
            package_root_from_executable_path(versioned, ExecutablePlatform::Linux)
                .expect("versioned"),
            PathBuf::from("/tmp/example/versions/2.0.37-linux-x86_64")
        );
        assert_eq!(
            package_root_from_executable_path(
                Path::new("/usr/bin/solstone"),
                ExecutablePlatform::Linux
            )
            .expect("usr"),
            PathBuf::from("/usr")
        );
        assert_eq!(
            package_root_from_executable_path(
                Path::new("/usr/bin/solstone (deleted)"),
                ExecutablePlatform::Linux
            )
            .expect("deleted path"),
            PathBuf::from("/usr")
        );
        assert_eq!(
            package_root_from_executable_path(
                Path::new("C:\\Program Files\\solstone\\bin\\solstone.exe"),
                ExecutablePlatform::Windows
            )
            .expect("windows"),
            PathBuf::from("C:\\Program Files\\solstone")
        );
        let unsupported = package_root_from_executable_path(
            Path::new("/tmp/target/debug/solstone"),
            ExecutablePlatform::Linux,
        )
        .expect_err("not bin");
        assert_eq!(unsupported.code, code::UNSUPPORTED_LOCATION);
        assert_eq!(unsupported.guidance, guidance::UNSUPPORTED_LOCATION);
    }

    #[cfg(unix)]
    #[test]
    fn macos_discovery_canonicalizes_a_journal_app_symlink() {
        let tmp = scratch();
        let runtime = tmp
            .path()
            .join("Journal.app/Contents/Resources/solstone-runtime");
        write_file(&runtime, "bin/solstone", b"app");
        let link = tmp.path().join("invoke");
        std::os::unix::fs::symlink(runtime.join("bin/solstone"), &link).expect("link");
        let root =
            package_root_from_executable_path(&link, ExecutablePlatform::Macos).expect("root");
        assert_eq!(root, runtime.canonicalize().expect("canonical runtime"));
    }

    #[test]
    fn macos_missing_path_is_manifest_missing_with_restart_guidance() {
        let missing = Path::new("/tmp/solstone-installed-payload-missing-canonical/bin/solstone");
        let error = package_root_from_executable_path(missing, ExecutablePlatform::Macos)
            .expect_err("missing");
        assert_eq!(error.code, code::MANIFEST_MISSING);
        assert_eq!(error.guidance, guidance::RESTART_UPDATE);
    }

    #[test]
    fn deleted_executable_without_a_manifest_uses_restart_guidance() {
        let tmp = scratch();
        let executable = tmp.path().join("bin").join("solstone (deleted)");
        let error =
            locate_installed_package(&executable, ExecutablePlatform::Linux).expect_err("missing");
        assert_eq!(error.code, code::MANIFEST_MISSING);
        assert_eq!(error.guidance, guidance::RESTART_UPDATE);
        assert!(error.path.as_deref().unwrap().ends_with(" (deleted)"));
    }

    #[test]
    fn discovery_does_not_walk_to_an_ancestor_or_a_checkout() {
        let tmp = scratch();
        let nested = tmp.path().join("a/b");
        write_file(&nested, "bin/exe", b"nested");
        base_tree(&tmp.path().join("a"));
        seal(&tmp.path().join("a"), COMPILED_VERSION, TARGET_LINUX_X86_64);
        write_file(tmp.path(), "pyproject.toml", b"[project]\n");
        write_file(tmp.path(), "solstone/talent/journal.md", b"talent");
        fs::create_dir_all(tmp.path().join(".git")).expect("git");
        let executable = nested.join("bin/exe");
        let error = locate_installed_package(&executable, ExecutablePlatform::Linux)
            .expect_err("no manifest");
        assert_eq!(error.code, code::MANIFEST_MISSING);
        assert_eq!(error.guidance, guidance::MANIFEST_MISSING);
    }

    #[test]
    fn current_executable_under_target_is_unsupported() {
        let executable = std::env::current_exe().expect("current exe");
        let error =
            package_root_from_executable_path(&executable, super::host_executable_platform())
                .expect_err("target");
        assert_eq!(error.code, code::UNSUPPORTED_LOCATION);
        assert_eq!(error.guidance, guidance::UNSUPPORTED_LOCATION);
    }

    #[test]
    fn header_order_checks_product_then_version_then_target_then_schema() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        let rendered = seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        let mut value: serde_json::Value = serde_json::from_slice(&rendered).expect("json");
        let newer = format!("{COMPILED_VERSION}.1");
        value["version"] = serde_json::Value::String(newer.clone());
        value["schema"] = serde_json::Value::String("solstone.installed-payload.future".into());
        value["note"] = serde_json::Value::Bool(true);
        write_file(
            root,
            INSTALLED_PAYLOAD_MANIFEST,
            &serde_json::to_vec(&value).expect("bytes"),
        );
        let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("newer");
        assert_eq!(error.code, code::RESTART_TO_FINISH_UPDATE);
        assert_eq!(error.guidance, guidance::RESTART_UPDATE);
        assert_eq!(
            error
                .versions
                .as_deref()
                .map(|(expected, found)| (expected.as_str(), found.as_str())),
            Some((COMPILED_VERSION, newer.as_str()))
        );

        value["version"] = serde_json::Value::String(COMPILED_VERSION.into());
        value["target"] = serde_json::Value::String(TARGET_LINUX_AARCH64.into());
        value.as_object_mut().expect("object").remove("note");
        value["schema"] = serde_json::Value::String(super::INSTALLED_PAYLOAD_SCHEMA.into());
        write_file(
            root,
            INSTALLED_PAYLOAD_MANIFEST,
            &serde_json::to_vec(&value).expect("bytes"),
        );
        let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("target");
        assert_eq!(error.code, code::WRONG_TARGET);
        assert_eq!(error.guidance, guidance::WRONG_TARGET);
        assert_eq!(
            error
                .targets
                .as_deref()
                .map(|(expected, found)| (expected.as_str(), found.as_str())),
            Some((TARGET_LINUX_X86_64, TARGET_LINUX_AARCH64))
        );

        value["product"] = serde_json::Value::String("other-product".into());
        value["version"] = serde_json::Value::String("0".into());
        value["target"] = serde_json::Value::String(TARGET_LINUX_X86_64.into());
        write_file(
            root,
            INSTALLED_PAYLOAD_MANIFEST,
            &serde_json::to_vec(&value).expect("bytes"),
        );
        let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("product");
        assert_eq!(error.code, code::WRONG_PRODUCT);
        assert_eq!(error.guidance, guidance::WRONG_PRODUCT);

        value["product"] = serde_json::Value::String(PRODUCT.into());
        value["version"] = serde_json::Value::String(COMPILED_VERSION.into());
        value["schema"] = serde_json::Value::String("solstone.installed-payload.future".into());
        write_file(
            root,
            INSTALLED_PAYLOAD_MANIFEST,
            &serde_json::to_vec(&value).expect("bytes"),
        );
        let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("schema");
        assert_eq!(error.code, code::MANIFEST_INVALID);
        assert_eq!(error.guidance, guidance::MANIFEST_INVALID);
    }

    #[test]
    fn admission_tolerates_installer_files_unrelated_trees_and_skips_generic_share() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        write_file(root, "lib/solstone_journal_models/keep.bin", b"weights");
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        write_file(root, ".release", b"release");
        write_file(root, ".archive-sha256", b"abc");
        write_file(root, ".install-transaction-1", b"txn");
        write_file(root, "share/doc/notes.txt", b"notes");
        write_file(root, "lib/solstone-other/stray.bin", b"stray");
        write_file(root, "bin/extra", b"extra");
        write_file(root, INSTALLED_PAYLOAD_SIGNATURE, b"reserved");
        fs::create_dir_all(root.join("lib/solstone-demo/empty")).expect("empty dir");
        let package = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("admit");
        package
            .member("lib/solstone-demo/model.bin")
            .expect("model");
        package.member("bin/solstone").expect("bin");
        package
            .member("lib/solstone_journal_models/keep.bin")
            .expect("weights");

        write_file(root, "share/LICENSE", b"rewritten-license-bytes");
        let package = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("license changed");
        package
            .member("lib/solstone-demo/model.bin")
            .expect("model still");
        package.member("bin/solstone").expect("bin still");
        fs::remove_file(root.join("share/LICENSE")).expect("remove license");
        let package = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("license missing");
        package
            .member("lib/solstone-demo/model.bin")
            .expect("model after");
        package.member("bin/solstone").expect("bin after");
    }

    #[test]
    fn census_refuses_unlisted_namespace_files_and_ignores_unlisted_bin() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        write_file(root, "lib/solstone_journal_models/keep.bin", b"weights");
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        for relative in [
            "lib/solstone-demo/extra.bin",
            "lib/solstone_journal_models/extra.bin",
            "share/solstone-journal/.DS_Store",
            "share/solstone-journal/licenses/ced/extra",
        ] {
            write_file(root, relative, b"extra");
            let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err(relative);
            assert_eq!(error.code, code::UNEXPECTED_FILE, "{relative}");
            assert_eq!(error.guidance, guidance::PACKAGE_MISMATCH);
            assert_eq!(error.path.as_deref(), Some(relative));
            fs::remove_file(root.join(relative)).expect("cleanup");
        }
    }

    #[test]
    fn admission_hashes_native_namespace_members_before_a_request() {
        let tmp = scratch();
        let root = tmp.path();
        write_file(root, "bin/solstone", b"core-bin");
        let natives = [
            ("lib/solstone-demo/libdemo.so", elf(b"-so-body!!")),
            ("lib/solstone-demo/libdemo.dylib", macho(b"-dylib-body")),
            ("lib/solstone-demo/engine", elf(b"-plain-body")),
        ];
        for (relative, bytes) in &natives {
            write_file(root, relative, bytes);
        }
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        for (relative, bytes) in &natives {
            let mut flipped = bytes.clone();
            *flipped.last_mut().expect("byte") ^= 0xff;
            write_file(root, relative, &flipped);
            let pkg = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64)
                .expect("admit succeeds on same-length flip");
            let error = pkg.member(relative).expect_err(relative);
            assert_eq!(error.code, code::MEMBER_CHANGED, "{relative}");
            assert_eq!(error.guidance, guidance::PACKAGE_MISMATCH);
            assert_eq!(error.path.as_deref(), Some(*relative));
            write_file(root, relative, bytes);
        }
        admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("restored");
    }

    #[test]
    fn streamed_checks_keep_split_headers_and_report_late_read_failures() {
        use std::io::{Error, ErrorKind, Read};

        struct FailOnce(Option<ErrorKind>);
        impl Read for FailOnce {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                match self.0.take() {
                    Some(kind) => Err(kind.into()),
                    None => Ok(0),
                }
            }
        }

        let path = "lib/solstone-a/lib/libx.so";
        let data = elf(&vec![42; 128 * 1024]);
        let listed = super::ListedFile {
            bytes: data.len() as u64,
            sha256: super::sha256_hex(&data).to_ascii_uppercase(),
        };
        let header = (&data[..1])
            .chain(FailOnce(Some(ErrorKind::Interrupted)))
            .chain(&data[1..2])
            .chain(&data[2..3])
            .chain(&data[3..]);
        assert!(super::check_member_bytes(header, path, &listed, false).unwrap());
        let plain = &b"data"[..];
        assert!(!super::check_member_bytes(plain, path, &listed, false).unwrap());
        let err = super::check_member_bytes(
            plain.chain(FailOnce(Some(ErrorKind::PermissionDenied))),
            path,
            &listed,
            false,
        )
        .expect_err("non-native siblings must still be readable");
        assert_eq!(err.code, code::MEMBER_UNREADABLE);
        assert_eq!(err.path.as_deref(), Some(path));
        assert_eq!(
            err.io.as_deref().map(Error::kind),
            Some(ErrorKind::PermissionDenied)
        );
    }

    #[test]
    fn request_scoped_native_hashing_and_isolation() {
        let tmp = scratch();
        let root = tmp.path();
        write_file(root, "bin/solstone", b"core-bin");
        write_file(root, "bin/helper", &elf(b"-helper-elf-"));
        write_file(root, "share/LICENSE", b"Apache-2.0");

        let libx = elf(&vec![42; 128 * 1024]);
        write_file(root, "lib/solstone-a/lib/libx.so", &libx);
        write_file(root, "lib/solstone-a/bin/tool", &elf(b"-tool-elf-"));
        write_file(root, "lib/solstone-a/share/ca.pem", b"PEM-CERTIFICATE");

        let liby = elf(b"-liby-so-body-");
        write_file(root, "lib/solstone-b/lib/liby.so", &liby);
        write_file(root, "lib/solstone-b/bin/tool_b", &elf(b"-tool-b-elf-"));

        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);

        // 1. Flip lib/solstone-a/lib/libx.so (same length)
        let mut flipped_x = libx.clone();
        *flipped_x.last_mut().unwrap() ^= 0xff;
        write_file(root, "lib/solstone-a/lib/libx.so", &flipped_x);

        let pkg = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("admit succeeds");

        // A request for lib/solstone-a/bin/tool and lib/solstone-a/share/ca.pem both return member-changed naming lib/solstone-a/lib/libx.so
        let err1 = pkg
            .member("lib/solstone-a/bin/tool")
            .expect_err("tool error");
        assert_eq!(err1.code, code::MEMBER_CHANGED);
        assert_eq!(err1.path.as_deref(), Some("lib/solstone-a/lib/libx.so"));

        let err2 = pkg
            .member("lib/solstone-a/share/ca.pem")
            .expect_err("ca error");
        assert_eq!(err2.code, code::MEMBER_CHANGED);
        assert_eq!(err2.path.as_deref(), Some("lib/solstone-a/lib/libx.so"));

        // bin/helper is native outside namespaces. Flipping a native in lib/solstone-a/ makes bin/helper return member-changed.
        let err_bin = pkg.member("bin/helper").expect_err("bin/helper error");
        assert_eq!(err_bin.code, code::MEMBER_CHANGED);
        assert_eq!(err_bin.path.as_deref(), Some("lib/solstone-a/lib/libx.so"));

        // A request for a member of lib/solstone-b/ still succeeds.
        assert!(pkg.member("lib/solstone-b/bin/tool_b").is_ok());

        // share/LICENSE or another non-native outside every namespace still resolves while a namespace native is flipped.
        assert!(pkg.member("share/LICENSE").is_ok());

        // Restore namespace A
        write_file(root, "lib/solstone-a/lib/libx.so", &libx);

        // 2. With the flip in namespace B, verify_installed_package returns member-changed for that B path.
        let mut flipped_y = liby.clone();
        *flipped_y.last_mut().unwrap() ^= 0xff;
        write_file(root, "lib/solstone-b/lib/liby.so", &flipped_y);

        let err_verify = verify_installed_package(root, COMPILED_VERSION, TARGET_LINUX_X86_64)
            .expect_err("verify fails");
        assert_eq!(err_verify.code, code::MEMBER_CHANGED);
        assert_eq!(
            err_verify.path.as_deref(),
            Some("lib/solstone-b/lib/liby.so")
        );
    }

    #[cfg(unix)]
    #[test]
    fn census_refuses_unlisted_symlink_and_fifo_and_admits_an_empty_directory() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        fs::create_dir_all(root.join("lib/solstone-demo/empty")).expect("empty");
        admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("empty dir");
        std::os::unix::fs::symlink("model.bin", root.join("lib/solstone-demo/alias"))
            .expect("link");
        let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("symlink");
        assert_eq!(error.code, code::UNSAFE_PATH);
        assert_eq!(error.path.as_deref(), Some("lib/solstone-demo/alias"));
        fs::remove_file(root.join("lib/solstone-demo/alias")).expect("unlink");
        nix::unistd::mkfifo(
            &root.join("lib/solstone-demo/pipe"),
            nix::sys::stat::Mode::S_IRUSR | nix::sys::stat::Mode::S_IWUSR,
        )
        .expect("fifo");
        let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("fifo");
        assert_eq!(error.code, code::UNSAFE_PATH);
        assert_eq!(error.path.as_deref(), Some("lib/solstone-demo/pipe"));
    }

    #[cfg(unix)]
    #[test]
    fn a_mode_000_member_is_unreadable_rather_than_missing() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        let locked = root.join("lib/solstone-demo/model.bin");
        let mut permissions = fs::metadata(&locked).expect("meta").permissions();
        permissions.set_mode(0o000);
        fs::set_permissions(&locked, permissions).expect("mode");
        let result = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        if nix::unistd::Uid::effective().is_root() {
            if let Err(error) = &result {
                assert_eq!(error.code, code::MEMBER_UNREADABLE);
                assert!(error.io.is_some());
                assert_ne!(error.code, code::MEMBER_MISSING);
            }
        } else {
            let error = result.expect_err("denied");
            assert_eq!(error.code, code::MEMBER_UNREADABLE);
            assert_eq!(error.guidance, guidance::MEMBER_UNREADABLE);
            assert_eq!(
                error.io.expect("os error").kind(),
                io::ErrorKind::PermissionDenied
            );
        }
    }

    #[test]
    fn upgrade_stops_at_the_version_before_any_member_reason() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        write_file(root, "lib/solstone-demo/gone.bin", b"gone");
        let rendered = seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        let mut value: serde_json::Value = serde_json::from_slice(&rendered).expect("json");
        let newer = format!("{COMPILED_VERSION}.1");
        value["version"] = serde_json::Value::String(newer.clone());
        value["schema"] = serde_json::Value::String("nope".into());
        value["extra"] = serde_json::Value::String("field".into());
        write_file(
            root,
            INSTALLED_PAYLOAD_MANIFEST,
            &serde_json::to_vec(&value).expect("bytes"),
        );
        write_file(root, "lib/solstone-demo/model.bin", b"different");
        fs::remove_file(root.join("lib/solstone-demo/gone.bin")).expect("remove");
        write_file(root, "lib/solstone-demo/added.bin", b"added");
        write_file(root, "lib/solstone-demo/model.bin.dpkg-new", b"partial");
        let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("upgrade");
        assert_eq!(error.code, code::RESTART_TO_FINISH_UPDATE);
        assert_eq!(error.guidance, guidance::RESTART_UPDATE);
        assert_eq!(
            error
                .versions
                .as_deref()
                .map(|(expected, found)| (expected.as_str(), found.as_str())),
            Some((COMPILED_VERSION, newer.as_str()))
        );
    }

    #[test]
    fn mixed_same_version_state_uses_the_restart_or_reinstall_guidance() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        write_file(root, "lib/solstone-demo/model.bin", b"new-bytes");
        write_file(root, "lib/solstone-demo/temp.bin", b"temp");
        let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("mixed");
        assert!(
            error.code == code::MEMBER_CHANGED || error.code == code::UNEXPECTED_FILE,
            "{}",
            error.code
        );
        assert_eq!(error.guidance, guidance::PACKAGE_MISMATCH);
    }

    #[test]
    fn use_time_checks_see_a_change_a_deletion_and_a_second_operation() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        let operation = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("admit");
        operation
            .member("lib/solstone-demo/model.bin")
            .expect("first");
        write_file(root, "lib/solstone-demo/model.bin", b"mutated-model");
        let error = operation
            .member("lib/solstone-demo/model.bin")
            .expect_err("changed");
        assert_eq!(error.code, code::MEMBER_CHANGED);
        assert_eq!(error.guidance, guidance::PACKAGE_MISMATCH);
        fs::remove_file(root.join("lib/solstone-demo/model.bin")).expect("delete");
        let error = operation
            .member("lib/solstone-demo/model.bin")
            .expect_err("deleted");
        assert_eq!(error.code, code::MEMBER_MISSING);
        assert_eq!(error.path.as_deref(), Some("lib/solstone-demo/model.bin"));

        write_file(root, "lib/solstone-demo/model.bin", b"model-bytes");
        let first = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("first op");
        first.member("lib/solstone-demo/model.bin").expect("hash");
        write_file(root, "lib/solstone-demo/model.bin", b"after-hashe");
        let second = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("second op");
        let error = second
            .member("lib/solstone-demo/model.bin")
            .expect_err("second");
        assert_eq!(error.code, code::MEMBER_CHANGED);
        let _keep_first = first;

        write_file(root, "lib/solstone-demo/model.bin", b"model-bytes");
        let held = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("held");
        held.member("lib/solstone-demo/model.bin")
            .expect("held hash");
        write_file(root, "lib/solstone-demo/model.bin", b"thread-muta");
        let root_buf = root.to_path_buf();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let other =
                    InstalledPackage::admit(&root_buf, COMPILED_VERSION, TARGET_LINUX_X86_64)
                        .expect("other");
                let error = other
                    .member("lib/solstone-demo/model.bin")
                    .expect_err("thread");
                assert_eq!(error.code, code::MEMBER_CHANGED);
            });
        });
        let _keep_held = held;
    }

    #[test]
    fn unsafe_manifest_paths_refuse() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        for files in [
            serde_json::json!([{"path":"../secret","bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]),
            serde_json::json!([{"path":"/etc/passwd","bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]),
            serde_json::json!([
                {"path":"bin/a","bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
                {"path":"bin/a","bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
            ]),
            serde_json::json!([
                {"path":"share/Readme","bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
                {"path":"share/readme","bytes":1,"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}
            ]),
            serde_json::json!([
                {"path":"bin/b","bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
                {"path":"bin/a","bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
            ]),
        ] {
            let document = serde_json::json!({
                "schema": super::INSTALLED_PAYLOAD_SCHEMA,
                "product": PRODUCT,
                "version": COMPILED_VERSION,
                "target": TARGET_LINUX_X86_64,
                "source_commit": "aaa",
                "files": files,
            });
            write_file(
                root,
                INSTALLED_PAYLOAD_MANIFEST,
                &serde_json::to_vec(&document).expect("json"),
            );
            let error = admit(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("path");
            assert_eq!(error.code, code::UNSAFE_PATH);
            assert_eq!(error.guidance, guidance::UNSAFE_PATH);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_between_root_and_member_refuses_and_an_ancestor_symlink_admits() {
        let tmp = scratch();
        let real = tmp.path().join("real");
        base_tree(&real);
        seal(&real, COMPILED_VERSION, TARGET_LINUX_X86_64);
        let link_parent = tmp.path().join("link-parent");
        std::os::unix::fs::symlink(&real, &link_parent).expect("ancestor");
        admit(&link_parent, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("ancestor admits");
        verify_installed_package(&link_parent, COMPILED_VERSION, TARGET_LINUX_X86_64)
            .expect("full");

        let moved = tmp.path().join("moved-lib");
        fs::rename(real.join("lib"), &moved).expect("move lib");
        std::os::unix::fs::symlink(&moved, real.join("lib")).expect("lib link");
        let error = admit(&real, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("lib symlink");
        assert_eq!(error.code, code::UNSAFE_PATH);

        fs::remove_file(real.join("lib")).expect("remove lib link");
        fs::rename(&moved, real.join("lib")).expect("restore lib");
        let file = real.join("lib/solstone-demo/model.bin");
        let parked = tmp.path().join("parked-model");
        fs::rename(&file, &parked).expect("park");
        std::os::unix::fs::symlink(&parked, &file).expect("member link");
        let error =
            admit(&real, COMPILED_VERSION, TARGET_LINUX_X86_64).expect_err("member symlink");
        assert_eq!(error.code, code::UNSAFE_PATH);
        assert_eq!(error.path.as_deref(), Some("lib/solstone-demo/model.bin"));
    }

    #[test]
    fn full_verification_hashes_every_listed_member() {
        let tmp = scratch();
        let root = tmp.path();
        base_tree(root);
        seal(root, COMPILED_VERSION, TARGET_LINUX_X86_64);
        verify_installed_package(root, COMPILED_VERSION, TARGET_LINUX_X86_64).expect("full");
        let mut license = fs::OpenOptions::new()
            .write(true)
            .open(root.join("share/LICENSE"))
            .expect("open");
        license.write_all(b"license-text!").expect("grow");
        let error = verify_installed_package(root, COMPILED_VERSION, TARGET_LINUX_X86_64)
            .expect_err("generic share");
        assert_eq!(error.code, code::MEMBER_CHANGED);
        assert_eq!(error.path.as_deref(), Some("share/LICENSE"));
    }
}
