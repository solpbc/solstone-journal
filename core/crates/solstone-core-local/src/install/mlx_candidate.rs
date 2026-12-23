// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! macOS MLX local provider candidate inspection and proof.

use solstone_core_cli_copy::MessageDetail;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::pins::{MLX_QWEN_MODEL_ID, MLX_QWEN_PINS, MLX_QWEN_REVISION, MlxFilePin};

pub const HELPER_ENV_KEY: &str = "SOLSTONE_MLX_HELPER";
pub const MODEL_DIR_ENV_KEY: &str = "SOLSTONE_MLX_MODEL_DIR";

pub fn resolve_override_path(path: PathBuf) -> PathBuf {
    let expanded = match path.to_str().and_then(|value| value.strip_prefix("~/")) {
        Some(remainder) => std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| home.join(remainder))
            .unwrap_or(path),
        None => path,
    };
    if expanded.is_absolute() {
        expanded
    } else {
        std::env::current_dir()
            .map(|directory| directory.join(&expanded))
            .unwrap_or(expanded)
    }
}

fn is_valid_helper_executable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = path.metadata() {
            if meta.permissions().mode() & 0o111 == 0 {
                return false;
            }
        } else {
            return false;
        }
    }
    let Some(parent) = path.parent() else {
        return false;
    };
    let metallib = parent
        .join("mlx-swift_Cmlx.bundle")
        .join("Contents")
        .join("Resources")
        .join("default.metallib");
    metallib.is_file()
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static FIXTURE_HELPER: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// A thread-bound packaged-helper fixture for admission/installer tests. The
/// ordinary executable/resource checks still run; no process is launched.
#[cfg(any(test, feature = "test-hooks"))]
pub struct MlxHelperTestGuard {
    _root: tempfile::TempDir,
    previous: Option<PathBuf>,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

#[cfg(any(test, feature = "test-hooks"))]
impl MlxHelperTestGuard {
    pub fn new() -> Self {
        let root = tempfile::tempdir().expect("MLX package fixture");
        let helper = root.path().join("mlx-helper");
        fs::write(&helper, b"fixture helper").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let resources = root.path().join("mlx-swift_Cmlx.bundle/Contents/Resources");
        fs::create_dir_all(&resources).unwrap();
        fs::write(
            resources.join("default.metallib"),
            b"fixture Metal resources",
        )
        .unwrap();
        let previous = FIXTURE_HELPER.with(|slot| slot.replace(Some(helper)));
        Self {
            _root: root,
            previous,
            _thread: std::marker::PhantomData,
        }
    }
}

#[cfg(any(test, feature = "test-hooks"))]
impl Default for MlxHelperTestGuard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(any(test, feature = "test-hooks"))]
impl Drop for MlxHelperTestGuard {
    fn drop(&mut self) {
        FIXTURE_HELPER.with(|slot| slot.replace(self.previous.take()));
    }
}

pub fn resolve_mlx_helper(override_opt: Option<&str>) -> Result<PathBuf, String> {
    resolve_mlx_helper_detail(override_opt).map_err(|error| error.to_string())
}

pub(super) fn resolve_mlx_helper_detail(
    override_opt: Option<&str>,
) -> Result<PathBuf, MessageDetail> {
    if let Some(explicit) = override_opt {
        let path = resolve_override_path(PathBuf::from(explicit));
        if is_valid_helper_executable(&path) {
            return path
                .canonicalize()
                .map_err(|error| error.to_string().into());
        }
        return Err(MessageDetail::message(
            "journal.cli.install.mlx.helper.explicit",
            [("path", &path.display())],
        ));
    }
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(path) = FIXTURE_HELPER.with(|slot| slot.borrow().clone()) {
        if is_valid_helper_executable(&path) {
            return path
                .canonicalize()
                .map_err(|error| error.to_string().into());
        }
        return Err("MLX package fixture is invalid".into());
    }
    if let Some(env_val) = std::env::var_os(HELPER_ENV_KEY) {
        let path = resolve_override_path(PathBuf::from(env_val));
        if is_valid_helper_executable(&path) {
            return path
                .canonicalize()
                .map_err(|error| error.to_string().into());
        }
        return Err(MessageDetail::message(
            "journal.cli.install.mlx.helper.override",
            [("path", &path.display())],
        ));
    }
    let executable = std::env::current_exe().ok();
    #[cfg(any(debug_assertions, test))]
    let dev_path = Some(Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/mlx-helper/DerivedData/Build/Products/Release/mlx-helper"
    )));
    #[cfg(not(any(debug_assertions, test)))]
    let dev_path: Option<&Path> = None;
    resolve_mlx_helper_from(executable.as_deref(), dev_path)
}

fn resolve_mlx_helper_from(
    executable: Option<&Path>,
    dev_path: Option<&Path>,
) -> Result<PathBuf, MessageDetail> {
    if let Some(parent) = executable.and_then(Path::parent) {
        let sibling_path = parent.join("mlx-helper");
        if is_valid_helper_executable(&sibling_path) {
            return sibling_path
                .canonicalize()
                .map_err(|error| error.to_string().into());
        }
    }
    if let Some(dev_path) = dev_path
        && is_valid_helper_executable(dev_path)
    {
        return dev_path
            .canonicalize()
            .map_err(|error| error.to_string().into());
    }
    Err(MessageDetail::message(
        "journal.cli.install.mlx.helper.missing",
        [],
    ))
}

pub fn resolve_mlx_model_dir(override_opt: Option<&str>) -> Result<PathBuf, String> {
    resolve_mlx_model_dir_detail(override_opt).map_err(|error| error.to_string())
}

pub(super) fn resolve_mlx_model_dir_detail(
    override_opt: Option<&str>,
) -> Result<PathBuf, MessageDetail> {
    if let Some(explicit) = override_opt {
        let path = resolve_override_path(PathBuf::from(explicit));
        if path.is_dir() {
            return path
                .canonicalize()
                .map_err(|error| error.to_string().into());
        }
        return Err(MessageDetail::message(
            "journal.cli.install.mlx.directory.explicit",
            [("path", &path.display())],
        ));
    }
    if let Some(env_val) = std::env::var_os(MODEL_DIR_ENV_KEY) {
        let path = resolve_override_path(PathBuf::from(env_val));
        if path.is_dir() {
            return path
                .canonicalize()
                .map_err(|error| error.to_string().into());
        }
        return Err(MessageDetail::message(
            "journal.cli.install.mlx.directory.override",
            [("path", &path.display())],
        ));
    }
    Err(MessageDetail::message(
        "journal.cli.install.mlx.directory.unset",
        [],
    ))
}

/// Operator paths take precedence; ordinary installs are journal-scoped generations.
pub fn model_directory(journal: &Path) -> PathBuf {
    std::env::var_os(MODEL_DIR_ENV_KEY)
        .map(|value| resolve_override_path(PathBuf::from(value)))
        .unwrap_or_else(|| super::pins::mlx_model_directory(journal))
}

pub fn artifact_target_json(pins: &[MlxFilePin]) -> (Value, String) {
    let mut sorted_pins = pins.to_vec();
    sorted_pins.sort_by_key(|p| p.name);
    let target = json!({
        "provider": "local",
        "backend": "mlx",
        "model_id": "local/qwen3.5-4b",
        "repo": MLX_QWEN_MODEL_ID,
        "revision": MLX_QWEN_REVISION,
        "pins": sorted_pins.iter().map(|p| json!({
            "name": p.name,
            "size": p.size,
            "sha256": p.sha256,
        })).collect::<Vec<_>>()
    });
    let canonical =
        super::fingerprint::canonical(target.clone()).expect("MLX identity is valid JSON");
    let sha256 = super::fingerprint::sha256(&canonical);
    (target, sha256)
}

fn check_extra_loadable_names(model_dir: &Path, pins: &[MlxFilePin]) -> Result<(), MessageDetail> {
    let read_dir = fs::read_dir(model_dir).map_err(|e| {
        MessageDetail::message("journal.cli.install.mlx.directory.read", [("error", &e)])
    })?;
    for entry in read_dir {
        let entry = entry.map_err(|e| {
            MessageDetail::message("journal.cli.install.mlx.entry.read", [("error", &e)])
        })?;
        let file_type = entry.file_type().map_err(|e| {
            MessageDetail::message("journal.cli.install.mlx.type.read", [("error", &e)])
        })?;
        let name = entry.file_name();
        // The download client's metadata directory is never a model input.
        if (file_type.is_dir() && name == ".cache")
            || (file_type.is_file() && name == ".generation.json")
        {
            continue;
        }
        if !pins.iter().any(|pin| name == pin.name) {
            return Err(MessageDetail::message(
                "journal.cli.install.mlx.input.extra",
                [("file", &name.to_string_lossy())],
            ));
        }
    }
    Ok(())
}

fn inspect_present_with_overrides(
    helper_override: Option<&str>,
    model_dir_override: Option<&str>,
    pins: &[MlxFilePin],
) -> Result<Value, (&'static str, MessageDetail)> {
    if pins.is_empty() {
        return Err((
            "empty_pins",
            MessageDetail::message("journal.cli.install.mlx.pins.missing", []),
        ));
    }
    let helper_path = match resolve_mlx_helper_detail(helper_override) {
        Ok(path) => path,
        Err(err) => return Err(("package_unavailable", err)),
    };
    let model_dir = match resolve_mlx_model_dir_detail(model_dir_override) {
        Ok(dir) => dir,
        Err(err) => return Err(("artifact_missing", err)),
    };
    if let Err(err) = check_extra_loadable_names(&model_dir, pins) {
        return Err(("artifact_stale", err));
    }
    for pin in pins {
        let file_path = model_dir.join(pin.name);
        let meta = match fs::metadata(&file_path) {
            Ok(m) => m,
            Err(_) => {
                return Err((
                    "artifact_missing",
                    MessageDetail::message(
                        "journal.cli.install.mlx.file.missing",
                        [("file", &pin.name)],
                    ),
                ));
            }
        };
        if !meta.is_file() {
            return Err((
                "artifact_missing",
                MessageDetail::message(
                    "journal.cli.install.mlx.file.regular",
                    [("file", &pin.name)],
                ),
            ));
        }
        if meta.len() != pin.size {
            return Err((
                "inventory_size_mismatch",
                MessageDetail::message(
                    "journal.cli.install.mlx.file.size",
                    [
                        ("file", &pin.name),
                        ("expected", &pin.size),
                        ("actual", &meta.len()),
                    ],
                ),
            ));
        }
    }
    let (target_json, target_sha256) = artifact_target_json(pins);
    Ok(json!({
        "provider": "local",
        "ready": true,
        "status": "ready",
        "reason_code": "ready",
        "target": {
            "model_id": "local/qwen3.5-4b",
            "target_fingerprint_json": target_json,
            "target_fingerprint_sha256": target_sha256,
        },
        "host": {
            "platform_supported": true,
            "backend": "mlx",
            "backend_reason": "Darwin MLX runtime",
        },
        "artifacts": {
            "model_id": "local/qwen3.5-4b",
            "binary_installed": true,
            "model_installed": true,
            "binary_path": helper_path.display().to_string(),
            "model_path": model_dir.display().to_string(),
            "projector_path": Value::Null,
        },
    }))
}

fn prove_artifacts_with_pins(
    model_dir: &Path,
    helper_path: &Path,
    pins: &[MlxFilePin],
) -> Result<Value, MessageDetail> {
    if pins.is_empty() {
        return Err(MessageDetail::message(
            "journal.cli.install.mlx.pins.empty",
            [],
        ));
    }
    if !is_valid_helper_executable(helper_path) {
        return Err(MessageDetail::message(
            "journal.cli.install.mlx.helper.invalid",
            [("path", &helper_path.display())],
        ));
    }
    if !model_dir.is_dir() {
        return Err(MessageDetail::message(
            "journal.cli.install.mlx.directory.invalid",
            [("path", &model_dir.display())],
        ));
    }
    check_extra_loadable_names(model_dir, pins)?;
    for pin in pins {
        let file_path = model_dir.join(pin.name);
        let meta = fs::metadata(&file_path).map_err(|e| {
            MessageDetail::message(
                "journal.cli.install.mlx.metadata.read",
                [("file", &pin.name), ("error", &e)],
            )
        })?;
        if !meta.is_file() {
            return Err(MessageDetail::message(
                "journal.cli.install.mlx.file.regular",
                [("file", &pin.name)],
            ));
        }
        if meta.len() != pin.size {
            return Err(MessageDetail::message(
                "journal.cli.install.mlx.file.size",
                [
                    ("file", &pin.name),
                    ("expected", &pin.size),
                    ("actual", &meta.len()),
                ],
            ));
        }
        let digest = super::manifest::sha256_file(&file_path).map_err(|e| {
            MessageDetail::message(
                "journal.cli.install.mlx.digest.read",
                [("file", &pin.name), ("error", &e)],
            )
        })?;
        if digest != pin.sha256 {
            return Err(MessageDetail::message(
                "journal.cli.install.mlx.file.digest",
                [
                    ("file", &pin.name),
                    ("expected", &pin.sha256),
                    ("actual", &digest),
                ],
            ));
        }
    }
    let (target_json, target_sha256) = artifact_target_json(pins);
    Ok(json!({
        "provider": "local",
        "ready": true,
        "status": "ready",
        "reason_code": "ready",
        "target": {
            "model_id": "local/qwen3.5-4b",
            "target_fingerprint_json": target_json,
            "target_fingerprint_sha256": target_sha256,
        },
        "host": {
            "platform_supported": true,
            "backend": "mlx",
            "backend_reason": "Darwin MLX runtime",
        },
        "artifacts": {
            "model_id": "local/qwen3.5-4b",
            "binary_installed": true,
            "model_installed": true,
            "binary_path": helper_path.display().to_string(),
            "model_path": model_dir.display().to_string(),
            "projector_path": Value::Null,
        },
    }))
}

pub fn inspect_verified_default(journal: &Path) -> Value {
    inspect_verified_default_detail(journal).0
}

pub(super) fn inspect_verified_default_detail(journal: &Path) -> (Value, Option<MessageDetail>) {
    let (mut readiness, detail) = inspect_present_default_detail(journal);
    if readiness["ready"] != true {
        return (readiness, detail);
    }
    let helper = Path::new(
        readiness["artifacts"]["binary_path"]
            .as_str()
            .expect("ready helper path"),
    );
    let model = Path::new(
        readiness["artifacts"]["model_path"]
            .as_str()
            .expect("ready model path"),
    );
    match prove_artifacts_with_pins(model, helper, &MLX_QWEN_PINS) {
        Ok(proof) => (proof, None),
        Err(error) => {
            readiness["ready"] = json!(false);
            readiness["status"] = json!("missing-or-mismatched");
            readiness["reason_code"] = json!("sha256_mismatch");
            readiness["detail"] = json!(error.to_string());
            (readiness, Some(error))
        }
    }
}

/// Fixture-only inspection with small model inputs; absent from production builds.
#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub fn inspect_fixture(helper: &Path, model: &Path, pins: &[MlxFilePin], verify: bool) -> Value {
    if verify {
        prove_artifacts_with_pins(model, helper, pins)
            .unwrap_or_else(|error| failure_readiness("sha256_mismatch", &error.to_string()))
    } else {
        inspect_present_with_overrides(helper.to_str(), model.to_str(), pins)
            .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()))
    }
}

pub fn inspect_present_default(journal: &Path) -> Value {
    inspect_present_default_detail(journal).0
}

// Managed model presence is a metadata check. Only a missing seal, a
// recognized interrupted write, or a missing/short member is repairable here.
fn managed_model_issue(directory: &Path) -> std::io::Result<Option<&'static str>> {
    use std::io::ErrorKind;
    let generation = super::pins::mlx_model_generation();
    if let Err(error) = fs::symlink_metadata(directory) {
        return if error.kind() == ErrorKind::NotFound {
            Ok(Some("manifest_missing"))
        } else {
            Err(error)
        };
    }
    let stages = super::manifest::model_stages(&generation, directory)?;
    let invalid = || std::io::Error::from(ErrorKind::InvalidData);
    if directory.join(".retiring.json").try_exists()? {
        return Err(invalid());
    }
    let mut damage = None;
    for member in &generation.files {
        let path = directory.join(&member.file);
        match fs::File::open(path) {
            Ok(file) => {
                let size = file.metadata()?.len();
                if size > member.size_bytes {
                    return Err(invalid());
                }
                if size < member.size_bytes {
                    damage = Some("inventory_size_mismatch");
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => damage = Some("artifact_missing"),
            Err(error) => return Err(error),
        }
    }
    let seal = directory.join(".generation.json");
    match fs::metadata(&seal) {
        Ok(meta)
            if meta.len() <= 65536
                && serde_json::from_slice::<
                    solstone_core_artifact_download::generation::Generation,
                >(&fs::read(seal)?)?
                    == generation => {}
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Some("manifest_missing")),
        _ => return Err(invalid()),
    }
    Ok(damage.or_else(|| (!stages.is_empty()).then_some("artifact_stale")))
}

fn inspect_present_default_detail(journal: &Path) -> (Value, Option<MessageDetail>) {
    let directory = model_directory(journal);
    let (mut readiness, detail) =
        match inspect_present_with_overrides(None, directory.to_str(), &MLX_QWEN_PINS) {
            Ok(readiness) => (readiness, None),
            Err((code, error)) => (failure_readiness(code, &error.to_string()), Some(error)),
        };
    let (target, hash) = artifact_target_json(&MLX_QWEN_PINS);
    let canonical = super::fingerprint::canonical(target).expect("valid MLX target");
    readiness["target"]["target_fingerprint_json"] = json!(canonical);
    readiness["target"]["target_fingerprint_sha256"] = json!(hash);
    readiness["install"] = super::status::read_observed_status(journal, "local")
        .ok()
        .filter(|state| state.target_fingerprint_sha256.as_deref() == Some(&hash))
        .and_then(|state| serde_json::to_value(state).ok())
        .unwrap_or(Value::Null);
    // A managed generation is unavailable until every member has been verified
    // and its exact control record published. Presence checks never hash weights.
    if std::env::var_os(MODEL_DIR_ENV_KEY).is_none()
        && readiness["reason_code"] != "package_unavailable"
    {
        match managed_model_issue(&directory) {
            Ok(None) => {}
            Ok(Some(code)) => {
                readiness["ready"] = json!(false);
                readiness["status"] = json!("missing-or-mismatched");
                readiness["reason_code"] = json!(code);
                readiness["proof"] =
                    json!({"model":{"status":"missing-or-mismatched","reason_code":code}});
                readiness["artifacts"]["model_installed"] = json!(false);
                if code != "manifest_missing"
                    && let Ok(helper) = resolve_mlx_helper_detail(None)
                {
                    readiness["artifacts"]["binary_installed"] = json!(true);
                    readiness["artifacts"]["binary_path"] = json!(helper);
                }
            }
            Err(_) => {
                readiness["ready"] = json!(false);
                readiness["status"] = json!("proof-unavailable");
                readiness["reason_code"] = json!("artifact_stale");
                readiness["artifacts"]["model_installed"] = json!(false);
                readiness["proof"] =
                    json!({"model":{"status":"proof-unavailable","reason_code":"artifact_stale"}});
            }
        }
    }
    (readiness, detail)
}

fn failure_readiness(reason_code: &str, detail: &str) -> Value {
    json!({
        "provider": "local",
        "ready": false,
        "status": "proof-unavailable",
        "reason_code": reason_code,
        "detail": detail,
        "target": {
            "model_id": "local/qwen3.5-4b",
            "target_fingerprint_json": Value::Null,
            "target_fingerprint_sha256": "",
        },
        "host": {
            "platform_supported": true,
            "backend": "mlx",
            "backend_reason": "Darwin MLX runtime",
        },
        "artifacts": {
            "model_id": "local/qwen3.5-4b",
            "binary_installed": false,
            "model_installed": false,
            "binary_path": Value::Null,
            "model_path": Value::Null,
            "projector_path": Value::Null,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::install::{fingerprint, pins};

    #[test]
    fn test_mlx_artifact_target_sha256_and_properties() {
        let (target, sha256) = artifact_target_json(&MLX_QWEN_PINS);
        assert_eq!(target["provider"], "local");
        assert_eq!(target["backend"], "mlx");
        assert_eq!(target["model_id"], "local/qwen3.5-4b");
        assert_eq!(target["repo"], MLX_QWEN_MODEL_ID);
        assert_eq!(target["revision"], MLX_QWEN_REVISION);
        assert!(!sha256.is_empty());

        // Target JSON has no llama.cpp pin or GGUF filenames
        let target_str = target.to_string();
        assert!(!target_str.contains("llama"));
        assert!(!target_str.contains(".gguf"));
        assert!(!target_str.contains("mmproj"));

        // Compare against GGUF model identity hash
        let gguf_identity = pins::model_identity("local/qwen3.5-4b").unwrap();
        let gguf_canonical = fingerprint::canonical(gguf_identity).unwrap();
        let gguf_sha256 = fingerprint::sha256(&gguf_canonical);
        assert_ne!(sha256, gguf_sha256);
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn test_mlx_candidate_full_lifecycle_and_rejections() {
        use crate::install::manifest;
        use std::os::unix::fs::PermissionsExt;

        let temp_dir = tempfile::Builder::new()
            .prefix("solstone-mlx-test-")
            .tempdir_in("/var/tmp")
            .expect("tempdir in /var/tmp");

        let helper_dir = temp_dir.path().join("helper");
        fs::create_dir_all(&helper_dir).unwrap();
        let helper_bin = helper_dir.join("mlx-helper");
        fs::write(&helper_bin, b"#!/bin/sh\nexit 0\n").unwrap();
        let mut perms = fs::metadata(&helper_bin).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&helper_bin, perms).unwrap();

        let bundle_res = helper_dir
            .join("mlx-swift_Cmlx.bundle")
            .join("Contents")
            .join("Resources");
        fs::create_dir_all(&bundle_res).unwrap();
        let metallib = bundle_res.join("default.metallib");
        fs::write(&metallib, b"metallib-dummy").unwrap();

        let model_dir = temp_dir.path().join("model");
        fs::create_dir_all(&model_dir).unwrap();

        // 1. Empty pins slice fails closed
        let empty_res = inspect_present_with_overrides(
            Some(helper_bin.to_str().unwrap()),
            Some(model_dir.to_str().unwrap()),
            &[],
        )
        .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()));
        assert_eq!(empty_res["ready"], false);
        assert_eq!(empty_res["reason_code"], "empty_pins");

        // Fixture pin
        let dummy_bytes = b"sample-config-contents";
        let dummy_sha256 = fingerprint::sha256(std::str::from_utf8(dummy_bytes).unwrap());
        let test_pins = [MlxFilePin {
            name: "config.json",
            size: dummy_bytes.len() as u64,
            sha256: Box::leak(dummy_sha256.into_boxed_str()),
        }];

        // 2. Missing required file
        let missing_res = inspect_present_with_overrides(
            Some(helper_bin.to_str().unwrap()),
            Some(model_dir.to_str().unwrap()),
            &test_pins,
        )
        .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()));
        assert_eq!(missing_res["ready"], false);
        assert_eq!(missing_res["reason_code"], "artifact_missing");

        // Write corrupt file (right size, wrong bytes)
        let config_file = model_dir.join("config.json");
        let wrong_bytes = vec![b'x'; dummy_bytes.len()];
        fs::write(&config_file, &wrong_bytes).unwrap();

        // 3. Presence passes because size matches, but prove fails with sha256 mismatch
        let corrupt_presence = inspect_present_with_overrides(
            Some(helper_bin.to_str().unwrap()),
            Some(model_dir.to_str().unwrap()),
            &test_pins,
        )
        .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()));
        assert_eq!(corrupt_presence["ready"], true);

        let corrupt_proof = prove_artifacts_with_pins(&model_dir, &helper_bin, &test_pins);
        assert!(corrupt_proof.is_err());
        assert!(
            corrupt_proof
                .unwrap_err()
                .to_string()
                .contains("sha256 mismatch")
        );

        // Write correct file bytes
        fs::write(&config_file, dummy_bytes).unwrap();

        // Prove succeeds and matches sha256_file
        let valid_proof = prove_artifacts_with_pins(&model_dir, &helper_bin, &test_pins).unwrap();
        assert_eq!(valid_proof["ready"], true);
        assert_eq!(
            manifest::sha256_file(&config_file).unwrap(),
            test_pins[0].sha256
        );

        // 4. Deliberately wrong pin sha256: presence still passes (does not hash), prove fails
        let wrong_hash_pins = [MlxFilePin {
            name: "config.json",
            size: dummy_bytes.len() as u64,
            sha256: "0000000000000000000000000000000000000000000000000000000000000000",
        }];
        let wrong_hash_presence = inspect_present_with_overrides(
            Some(helper_bin.to_str().unwrap()),
            Some(model_dir.to_str().unwrap()),
            &wrong_hash_pins,
        )
        .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()));
        assert_eq!(wrong_hash_presence["ready"], true);

        let wrong_hash_proof = prove_artifacts_with_pins(&model_dir, &helper_bin, &wrong_hash_pins);
        assert!(wrong_hash_proof.is_err());

        // 5. Extra generation_config.json fails presence
        let extra_gen = model_dir.join("generation_config.json");
        fs::write(&extra_gen, b"{}").unwrap();
        let extra_gen_res = inspect_present_with_overrides(
            Some(helper_bin.to_str().unwrap()),
            Some(model_dir.to_str().unwrap()),
            &test_pins,
        )
        .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()));
        assert_eq!(extra_gen_res["ready"], false);
        assert_eq!(extra_gen_res["reason_code"], "artifact_stale");
        fs::remove_file(&extra_gen).unwrap();

        // 6. Extra .safetensors file fails presence
        let extra_safe = model_dir.join("other.safetensors");
        fs::write(&extra_safe, b"weights").unwrap();
        let extra_safe_res = inspect_present_with_overrides(
            Some(helper_bin.to_str().unwrap()),
            Some(model_dir.to_str().unwrap()),
            &test_pins,
        )
        .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()));
        assert_eq!(extra_safe_res["ready"], false);
        assert_eq!(extra_safe_res["reason_code"], "artifact_stale");
        fs::remove_file(&extra_safe).unwrap();

        // 7. Missing metallib fails helper validation
        fs::remove_file(&metallib).unwrap();
        let no_metallib = inspect_present_with_overrides(
            Some(helper_bin.to_str().unwrap()),
            Some(model_dir.to_str().unwrap()),
            &test_pins,
        )
        .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()));
        assert_eq!(no_metallib["ready"], false);
        assert_eq!(no_metallib["reason_code"], "package_unavailable");

        // 8. Invalid helper override with nonexistent path
        let bad_helper = inspect_present_with_overrides(
            Some("/nonexistent/helper"),
            Some(model_dir.to_str().unwrap()),
            &test_pins,
        )
        .unwrap_or_else(|(code, error)| failure_readiness(code, &error.to_string()));
        assert_eq!(bad_helper["ready"], false);
        assert_eq!(bad_helper["reason_code"], "package_unavailable");
    }

    #[test]
    fn mlx_helper_prefers_installed_sibling_and_release_omits_dev_fallback() {
        let make_helper = |dir: &Path| {
            fs::create_dir_all(dir).unwrap();
            let helper = dir.join("mlx-helper");
            fs::write(&helper, b"helper").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&helper, fs::Permissions::from_mode(0o755)).unwrap();
            }
            let resources = dir.join("mlx-swift_Cmlx.bundle/Contents/Resources");
            fs::create_dir_all(&resources).unwrap();
            fs::write(resources.join("default.metallib"), b"metallib").unwrap();
            helper
        };

        let root = tempfile::tempdir().unwrap();
        let pkg_bin = root.path().join("pkg/bin");
        let installed = make_helper(&pkg_bin);
        let dev = make_helper(&root.path().join("dev"));
        let executable = pkg_bin.join("solstone-core");

        assert_eq!(
            resolve_mlx_helper_from(Some(&executable), Some(&dev)).unwrap(),
            installed.canonicalize().unwrap()
        );

        fs::remove_file(&installed).unwrap();

        assert_eq!(
            resolve_mlx_helper_from(Some(&executable), Some(&dev)).unwrap(),
            dev.canonicalize().unwrap()
        );
        assert!(resolve_mlx_helper_from(Some(&executable), None).is_err());
    }
}
