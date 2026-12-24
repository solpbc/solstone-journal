// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::fingerprint;

pub const MANIFEST_NAME: &str = ".solstone-provider-manifest.json";
#[cfg(unix)]
const PRIVATE_MODE: u32 = 0o600;

pub fn artifact_manifest_path(root: &Path) -> PathBuf {
    root.join(MANIFEST_NAME)
}

pub(crate) fn manifest_temp_name(file_name: &OsStr) -> OsString {
    let mut temporary = OsString::from(".");
    temporary.push(file_name);
    temporary.push(".tmp");
    temporary
}

pub fn runtime_inventory(root: &Path, exclude_names: &[String]) -> Result<Vec<Value>, String> {
    let mut output = Vec::new();
    walk_files(root, &mut |path| {
        if is_provider_manifest(path)
            || path.file_name().is_some_and(|name| {
                exclude_names
                    .iter()
                    .any(|excluded| name == std::ffi::OsStr::new(excluded))
            })
        {
            return Ok(());
        }
        let relative = path
            .strip_prefix(root)
            .map_err(|error| error.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let role = if path.file_name().is_some_and(|name| name == "llama-server") {
            "runtime_binary"
        } else {
            "runtime_support"
        };
        output.push(inventory_entry(path, relative, role)?);
        Ok(())
    })?;
    Ok(output)
}

pub fn inventory_for_tree(root: &Path, role: &str) -> Result<Vec<Value>, String> {
    let mut output = Vec::new();
    walk_files(root, &mut |path| {
        if is_provider_manifest(path) {
            return Ok(());
        }
        let relative = path
            .strip_prefix(root)
            .map_err(|error| error.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        output.push(inventory_entry(path, relative, role)?);
        Ok(())
    })?;
    Ok(output)
}

/// Inventory only named pinned members, without adopting transfer sidecars or
/// unrelated owner files that happen to share a legacy directory.
pub fn inventory_for_members(
    root: &Path,
    names: &[&str],
    role: &str,
) -> Result<Vec<Value>, String> {
    inventory_for_members_with_cancel(root, names, role, None).map_err(|error| error.to_string())
}

pub(super) fn inventory_for_members_with_cancel(
    root: &Path,
    names: &[&str],
    role: &str,
    cancelled: Option<&dyn Fn() -> bool>,
) -> Result<Vec<Value>, solstone_core_artifact_download::ArchiveError> {
    names
        .iter()
        .map(|name| inventory_entry_with_cancel(&root.join(name), (*name).into(), role, cancelled))
        .collect()
}

pub fn build_manifest(
    provider: &str,
    unit: &str,
    target_fingerprint_sha256: &str,
    source: Value,
    mut inventory: Vec<Value>,
    external_root: Option<&Path>,
    attempt_id: Option<&str>,
) -> Result<Value, String> {
    let source = normalize_source(source)?;
    inventory.sort_by_key(|entry| {
        (
            entry["role"].as_str().unwrap_or_default().to_owned(),
            entry["relative_path"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        )
    });
    Ok(
        json!({"schema_version":1,"provider":provider,"unit":unit,"target_fingerprint_sha256":target_fingerprint_sha256,"created_by_attempt_id":attempt_id,"external_root":external_root.map(|root|root.display().to_string()),"source":source,"inventory":inventory}),
    )
}

type ModelGeneration = solstone_core_artifact_download::generation::Generation;

fn generation_stage_name(name: &OsStr) -> bool {
    let Some(fields) = name
        .to_str()
        .and_then(|s| s.strip_prefix("_tmp_"))
        .and_then(|s| s.strip_suffix(".tmp"))
    else {
        return false;
    };
    let parts: Vec<_> = fields.split('_').collect();
    matches!(parts.len(), 2 | 3)
        && parts.iter().all(|part| {
            part.parse::<u64>()
                .is_ok_and(|number| number.to_string() == *part)
        })
        && parts[0].parse::<u32>().is_ok_and(|pid| pid > 0)
}

// Compare against the writer's own serialization, including partial writes.
// Only the old attempt and runtime-dependent target digest can differ.
fn provider_stage_matches(generation: &ModelGeneration, bytes: &[u8]) -> std::io::Result<bool> {
    let inventory = generation
        .files
        .iter()
        .map(|member| {
            json!({
                "relative_path": member.file,
                "role": "model",
                "size": member.size_bytes,
                "sha256": member.sha256
            })
        })
        .collect();
    let template = build_manifest(
        "local",
        "local-model",
        &"x".repeat(64),
        json!({"pin_identity":generation.identity}),
        inventory,
        None,
        Some(&"x".repeat(32)),
    )
    .map_err(std::io::Error::other)?;
    let mut expected = serde_json::to_vec_pretty(&template)?;
    expected.push(b'\n');
    for (field, len) in [
        ("created_by_attempt_id", 32),
        ("target_fingerprint_sha256", 64),
    ] {
        let prefix = format!("\"{field}\": \"");
        let start = expected
            .windows(prefix.len())
            .position(|part| part == prefix.as_bytes())
            .expect("manifest field")
            + prefix.len();
        for (slot, byte) in expected[start..start + len]
            .iter_mut()
            .zip(bytes.iter().skip(start))
        {
            if !byte.is_ascii_hexdigit() || byte.is_ascii_uppercase() {
                return Ok(false);
            }
            *slot = *byte;
        }
    }
    Ok(expected.starts_with(bytes))
}

fn plain(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !meta.file_type().is_symlink()
}

// Inspect the entire directory before moving anything. A recognizable name
// alone never authorizes moving its contents.
pub(super) fn model_stages(
    generation: &ModelGeneration,
    root: &Path,
) -> std::io::Result<Vec<PathBuf>> {
    let invalid = || std::io::Error::from(std::io::ErrorKind::InvalidData);
    let meta = fs::symlink_metadata(root)?;
    if !plain(&meta) || !meta.is_dir() {
        return Err(invalid());
    }
    let mut stages = vec![];
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if !plain(&meta) || !meta.is_file() {
            return Err(invalid());
        }
        if generation
            .files
            .iter()
            .any(|member| name == member.file.as_str())
            || name == ".generation.json"
            || name == ".retiring.json"
            || (generation.unit == "local-model" && name == MANIFEST_NAME)
        {
            continue;
        }
        if meta.len() > 65536 {
            return Err(invalid());
        }
        let recognized = if generation_stage_name(&name) {
            serde_json::to_vec(generation)?.starts_with(&fs::read(&path)?)
        } else if generation.unit == "local-model"
            && name == manifest_temp_name(OsStr::new(MANIFEST_NAME))
        {
            provider_stage_matches(generation, &fs::read(&path)?)?
        } else {
            false
        };
        if !recognized {
            return Err(invalid());
        }
        stages.push(path);
    }
    Ok(stages)
}

pub(super) fn seal_model(
    generation: &solstone_core_artifact_download::generation::Generation,
    root: &Path,
    cancelled: Option<&dyn Fn() -> bool>,
) -> Result<(), solstone_core_artifact_download::ArchiveError> {
    let stages = model_stages(generation, root)?;
    if !stages.is_empty() {
        if cancelled.is_some_and(|check| check()) {
            return Err(std::io::Error::from(std::io::ErrorKind::Interrupted).into());
        }
        // The installer holds the generation write lock. Retain the bytes in
        // a unique sibling outside the sealed inventory, including on error.
        let mut builder = tempfile::Builder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o700));
        }
        let retained = builder
            .prefix(".interrupted-")
            .tempdir_in(root.parent().expect("model directory"))?
            .keep();
        for path in stages {
            fs::rename(&path, retained.join(path.file_name().expect("stage name")))?;
        }
    }
    generation.seal_with_cancel(root, cancelled)
}

pub fn write_manifest(path: &Path, manifest: &Value) -> Result<Value, String> {
    if !manifest.is_object() {
        return Err("provider artifact manifest must be an object".to_owned());
    }
    let parent = path.parent().ok_or("manifest path has no parent")?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let temporary = parent.join(manifest_temp_name(
        path.file_name().ok_or("manifest file name")?,
    ));
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&temporary)
        .map_err(|error| error.to_string())?;
    set_private(&file).map_err(|error| error.to_string())?;
    file.write_all(
        serde_json::to_string_pretty(manifest)
            .map_err(|error| error.to_string())?
            .as_bytes(),
    )
    .map_err(|error| error.to_string())?;
    file.write_all(b"\n").map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    fs::rename(temporary, path).map_err(|error| error.to_string())?;
    Ok(manifest.clone())
}

pub fn prove_manifest(path: &Path, pin_identity: &Value) -> Value {
    prove_manifest_required(path, pin_identity, &[])
}

/// Hash the inventory once and require the named launch artifacts within it.
pub fn prove_manifest_required(path: &Path, pin_identity: &Value, required: &[&str]) -> Value {
    check_manifest(path, pin_identity, None, required, true)
}

/// Prove one named inventory member while preserving the manifest proof's
/// status and reason-code vocabulary.
pub fn prove_manifest_member(path: &Path, pin_identity: &Value, member: &str) -> Value {
    check_manifest(path, pin_identity, Some(member), &[], true)
}

/// Check the pinned inventory and member sizes without reading artifact bytes.
/// This is an installation-presence check, not an integrity proof.
pub fn inspect_manifest(path: &Path, pin_identity: &Value) -> Value {
    inspect_manifest_required(path, pin_identity, &[])
}

/// Presence check that also requires the named launch artifacts in inventory.
pub fn inspect_manifest_required(path: &Path, pin_identity: &Value, required: &[&str]) -> Value {
    check_manifest(path, pin_identity, None, required, false)
}

/// Presence check for one named member of a pinned manifest.
pub fn inspect_manifest_member(path: &Path, pin_identity: &Value, member: &str) -> Value {
    check_manifest(path, pin_identity, Some(member), &[], false)
}

fn check_manifest(
    path: &Path,
    pin_identity: &Value,
    wanted_member: Option<&str>,
    required: &[&str],
    verify_bytes: bool,
) -> Value {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return proof("missing-or-mismatched", "manifest_missing");
        }
        Err(_) => return proof("proof-unavailable", "manifest_io_error"),
    };
    let manifest: Value = match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) if value.is_object() => value,
        Ok(_) | Err(_) => return proof("missing-or-mismatched", "manifest_malformed"),
    };
    let expected = normalize_pin_identity(pin_identity).unwrap_or(Value::Null);
    if manifest.pointer("/source/pin_identity") != Some(&expected) {
        return proof("missing-or-mismatched", "manifest_pin_mismatch");
    }
    let root = manifest
        .get("external_root")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| path.parent().unwrap_or(Path::new(".")).to_path_buf());
    let Some(inventory) = manifest.get("inventory").and_then(Value::as_array) else {
        return proof("missing-or-mismatched", "manifest_malformed");
    };
    let mut found_member = wanted_member.is_none();
    let mut missing_required = required.to_vec();
    for entry in inventory {
        let Some(relative_path) = entry.get("relative_path").and_then(Value::as_str) else {
            return proof("missing-or-mismatched", "inventory_malformed");
        };
        if wanted_member.is_some_and(|member| member != relative_path) {
            continue;
        }
        found_member = true;
        let relative = Path::new(relative_path);
        if relative.is_absolute()
            || relative.components().any(|component| {
                matches!(
                    component,
                    std::path::Component::ParentDir
                        | std::path::Component::RootDir
                        | std::path::Component::Prefix(_)
                )
            })
        {
            return proof("missing-or-mismatched", "inventory_malformed");
        }
        let member = root.join(relative);
        if !member.is_file() {
            return proof("missing-or-mismatched", "inventory_member_missing");
        }
        let expected_hash = entry.get("sha256").and_then(Value::as_str).unwrap_or("");
        if expected_hash.is_empty() {
            return proof("missing-or-mismatched", "expected_hash_unavailable");
        }
        if verify_bytes {
            if sha256_file(&member).ok().as_deref() != Some(expected_hash) {
                return proof("missing-or-mismatched", "sha256_mismatch");
            }
        } else {
            let Some(expected_size) = entry.get("size").and_then(Value::as_u64) else {
                return proof("missing-or-mismatched", "inventory_malformed");
            };
            if fs::metadata(&member).map_or(true, |metadata| metadata.len() != expected_size) {
                return proof("missing-or-mismatched", "inventory_size_mismatch");
            }
        }
        missing_required.retain(|required| *required != relative_path);
    }
    if !found_member || !missing_required.is_empty() {
        return proof("missing-or-mismatched", "inventory_member_missing");
    }
    proof("ready", "ready")
}

pub fn cuda_trust(artifact: &Path, declared: &[String]) -> Value {
    match fs::read(artifact) {
        Err(_) => json!({"trust":"unavailable","reason_code":"cuda_runtime_artifact_unreadable"}),
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            let found: std::collections::BTreeSet<_> = ["sm_86", "sm_89", "sm_120a", "sm_121a"]
                .into_iter()
                .filter(|arch| text.contains(arch))
                .map(ToOwned::to_owned)
                .collect();
            let declared: std::collections::BTreeSet<_> = declared.iter().cloned().collect();
            if declared.is_subset(&found) {
                json!({"trust":"trusted","declared_arch_set":declared,"embedded_arch_set":found})
            } else {
                json!({"trust":"absent","reason_code":"cuda_runtime_arch_mismatch","declared_arch_set":declared,"embedded_arch_set":found})
            }
        }
    }
}

fn inventory_entry(path: &Path, relative_path: String, role: &str) -> Result<Value, String> {
    inventory_entry_with_cancel(path, relative_path, role, None).map_err(|error| error.to_string())
}

fn inventory_entry_with_cancel(
    path: &Path,
    relative_path: String,
    role: &str,
    cancelled: Option<&dyn Fn() -> bool>,
) -> Result<Value, solstone_core_artifact_download::ArchiveError> {
    Ok(
        json!({"relative_path":relative_path,"role":role,"size":fs::metadata(path)?.len(),"sha256":solstone_core_artifact_download::sha256_file_with_cancel(path, cancelled)?}),
    )
}
pub(crate) fn sha256_file(path: &Path) -> Result<String, String> {
    solstone_core_artifact_download::sha256_file_with_cancel(path, None)
        .map_err(|error| error.to_string())
}
fn normalize_source(source: Value) -> Result<Value, String> {
    let canonical = fingerprint::canonical(source)?;
    let mut source: Value = serde_json::from_str(&canonical).map_err(|error| error.to_string())?;
    if source.get("pin_identity").is_none() {
        source = json!({"pin_identity":source});
    }
    Ok(source)
}
fn normalize_pin_identity(identity: &Value) -> Result<Value, String> {
    serde_json::from_str(&fingerprint::canonical(identity.clone())?)
        .map_err(|error| error.to_string())
}
fn proof(status: &str, reason_code: &str) -> Value {
    json!({"status":status,"reason_code":reason_code,"cache_hit":false})
}
fn is_provider_manifest(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        name == OsStr::new(MANIFEST_NAME) || name == manifest_temp_name(OsStr::new(MANIFEST_NAME))
    })
}
fn walk_files(
    root: &Path,
    callback: &mut impl FnMut(&Path) -> Result<(), String>,
) -> Result<(), String> {
    for entry in fs::read_dir(root).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_dir()
        {
            walk_files(&path, callback)?;
        } else if path.is_file() {
            callback(&path)?;
        }
    }
    Ok(())
}
fn set_private(_file: &File) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        _file.set_permissions(fs::Permissions::from_mode(PRIVATE_MODE))?;
    }
    Ok(())
}
