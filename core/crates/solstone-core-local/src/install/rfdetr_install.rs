// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Runtime installation for the bundled rf-detr.cpp detector.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use solstone_core_cli_copy::ENGLISH;
use thiserror::Error;

use super::{archive, fit_report, rfdetr_compiled_expectation};

pub const ENGINE_VERSION: &str = "v0.1.0-solpbc.5";
pub const ENGINE_PROVENANCE_REF: &str = "ec73712e";
pub const RFDETR_ENGINE_LINUX_CPU_X64_TARBALL_SHA256: &str =
    "56231d6675395ed790dba882e0335e4c79616427af558b1820975951cd9d14a7";
pub const RFDETR_ENGINE_LINUX_CPU_X64_BINARY_SHA256: &str =
    "6f225708e4b9dafc39a085f1323bc426ca037b746b3be9c7c571d9be494306af";
pub const RFDETR_ENGINE_LINUX_CPU_ARM64_TARBALL_SHA256: &str =
    "2c11e1af6986571d4d9f4d2cf377018973095b10c234a9da40a3edf45cf11f9d";
pub const RFDETR_ENGINE_LINUX_CPU_ARM64_BINARY_SHA256: &str =
    "14c47251ffd61a3ef0dc358c4b6a88d8718c5c3f266f4d79db9ae1440e3b6ecc";
pub const RFDETR_ENGINE_MACOS_METAL_ARM64_TARBALL_SHA256: &str =
    "46b497950c7a73000007abdb9ef54bc8b46ba0a46dcf26f6c0ae51fccd21ad71";
pub const RFDETR_ENGINE_MACOS_METAL_ARM64_BINARY_SHA256: &str =
    "f15d89e24d44245e2288e0d9839e54d4495d6ebf1071e1f906805f2989d18c9e";
pub const RFDETR_MODEL_SHA256: &str =
    "d798cc448faa53209b88fc905c91beb1dd104634b95f6948cc4877540a8fd3ee";

const BINARY: &str = "rfdetr-cli";
const MODEL_REVISION: &str = "c3dc0c037df499f5503545247df6618415fca643";
const MODEL_FILE: &str = "rfdetr-nano-f16.gguf";
const MODEL_REPO: &str = "mudler/rfdetr-cpp-nano";
const MODEL_SIZE: u64 = 63_439_488;
const SIDECAR: &str = ".rfdetr-install.json";
const MACOS_DELIVERY_SLOT_ID: &str = "rfdetr-macos-metal-arm64";

#[derive(Debug, Clone, Copy)]
pub struct EngineSpec {
    pub filename: &'static str,
    pub tarball_sha256: &'static str,
    pub tarball_size: u64,
    pub binary_sha256: &'static str,
    pub expected_member_path: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct ModelSpec {
    pub sha256: &'static str,
    pub size: u64,
}

#[derive(Debug, Error)]
#[error("{message}")]
pub struct RfdetrInstallError {
    pub reason_code: String,
    message: String,
    pub exit_code: u8,
}

impl RfdetrInstallError {
    pub fn new(reason_code: impl Into<String>, message: impl Into<String>, exit_code: u8) -> Self {
        Self {
            reason_code: reason_code.into(),
            message: message.into(),
            exit_code,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RfdetrInstallRecord {
    Installed,
    PlatformUnavailable,
}

#[derive(Debug, Serialize, Deserialize)]
struct Sidecar {
    #[serde(skip_serializing_if = "Option::is_none")]
    artifact_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    engine_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    engine_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_repo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_revision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_sha256: Option<String>,
    status: String,
}

pub fn rfdetr_platform_supported(os_name: &str, arch: &str) -> bool {
    rfdetr_artifact_key(os_name, arch).is_some() || rfdetr_uses_package_payload(os_name, arch)
}

pub fn rfdetr_uses_package_payload(os_name: &str, arch: &str) -> bool {
    matches!(
        (os_name, arch.to_ascii_lowercase().as_str()),
        ("windows", "amd64" | "x64" | "x86_64" | "arm64" | "aarch64")
    )
}

pub fn rfdetr_artifact_key(os_name: &str, arch: &str) -> Option<&'static str> {
    match (os_name, arch.to_ascii_lowercase().as_str()) {
        ("darwin", "arm64") => Some("macos-metal-arm64"),
        ("linux", "amd64" | "x64" | "x86_64") => Some("linux-cpu-x64"),
        ("linux", "arm64" | "aarch64") => Some("linux-cpu-arm64"),
        _ => None,
    }
}

fn root(journal: &Path) -> PathBuf {
    journal.join("cache/providers/rfdetr")
}

pub fn binary_path(journal: &Path, key: &str) -> PathBuf {
    root(journal)
        .join(ENGINE_VERSION)
        .join("engine")
        .join(key)
        .join(BINARY)
}

pub fn model_path(journal: &Path) -> PathBuf {
    root(journal)
        .join("model")
        .join(MODEL_REVISION)
        .join(MODEL_FILE)
}

fn sidecar_path(journal: &Path) -> PathBuf {
    root(journal).join(SIDECAR)
}
fn extract_path(journal: &Path, key: &str) -> PathBuf {
    binary_path(journal, key).parent().unwrap().join(".extract")
}

#[cfg(test)]
fn engine_spec(key: &str) -> Result<&'static EngineSpec, RfdetrInstallError> {
    engine_spec_in(ENGLISH, key)
}

fn engine_spec_in(locale: &str, key: &str) -> Result<&'static EngineSpec, RfdetrInstallError> {
    const X64: EngineSpec = EngineSpec {
        filename: "rfdetr-v0.1.0-solpbc.5-bin-linux-cpu-x64.tar.gz",
        tarball_sha256: RFDETR_ENGINE_LINUX_CPU_X64_TARBALL_SHA256,
        tarball_size: 952_974,
        binary_sha256: RFDETR_ENGINE_LINUX_CPU_X64_BINARY_SHA256,
        expected_member_path: None,
    };
    const ARM64: EngineSpec = EngineSpec {
        filename: "rfdetr-v0.1.0-solpbc.5-bin-linux-cpu-arm64.tar.gz",
        tarball_sha256: RFDETR_ENGINE_LINUX_CPU_ARM64_TARBALL_SHA256,
        tarball_size: 869_316,
        binary_sha256: RFDETR_ENGINE_LINUX_CPU_ARM64_BINARY_SHA256,
        expected_member_path: None,
    };
    match key {
        "linux-cpu-x64" => Ok(&X64),
        "linux-cpu-arm64" => Ok(&ARM64),
        "macos-metal-arm64" => macos_engine_spec_in(locale),
        _ => unreachable!("only rfdetr_artifact_key outputs reach engine_spec"),
    }
}

#[cfg(test)]
fn build_macos_engine_spec(
    contract: Option<rfdetr_compiled_expectation::CompiledDeliveryContract>,
) -> Result<EngineSpec, RfdetrInstallError> {
    build_macos_engine_spec_in(ENGLISH, contract)
}

fn build_macos_engine_spec_in(
    locale: &str,
    contract: Option<rfdetr_compiled_expectation::CompiledDeliveryContract>,
) -> Result<EngineSpec, RfdetrInstallError> {
    let contract = contract.ok_or_else(|| {
        RfdetrInstallError::new(
            "compiled_delivery_contract_missing",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.install.rfdetr.contract.missing",
                &[],
            ),
            65,
        )
    })?;
    if contract.slot_id != MACOS_DELIVERY_SLOT_ID {
        let actual = format!("{:?}", contract.slot_id);
        let expected = format!("{MACOS_DELIVERY_SLOT_ID:?}");
        return Err(RfdetrInstallError::new(
            "compiled_delivery_contract_invalid",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.install.rfdetr.contract.slot",
                [("actual", &actual), ("expected", &expected)],
            ),
            65,
        ));
    }
    Ok(EngineSpec {
        filename: "rfdetr-v0.1.0-solpbc.5-bin-macos-metal-arm64.tar.gz",
        tarball_sha256: contract.archive_sha256,
        tarball_size: contract.archive_size,
        binary_sha256: contract.executable_sha256,
        expected_member_path: Some(contract.executable_member_path),
    })
}

fn macos_engine_spec_in(locale: &str) -> Result<&'static EngineSpec, RfdetrInstallError> {
    static SPEC: OnceLock<EngineSpec> = OnceLock::new();
    let spec =
        build_macos_engine_spec_in(locale, rfdetr_compiled_expectation::MACOS_DELIVERY_CONTRACT)?;
    Ok(SPEC.get_or_init(|| spec))
}

fn model_spec() -> &'static ModelSpec {
    const MODEL: ModelSpec = ModelSpec {
        sha256: RFDETR_MODEL_SHA256,
        size: MODEL_SIZE,
    };
    &MODEL
}

/// Locate a bundled RF-DETR payload without creating or changing any state.
pub fn resolve_rfdetr_asset(filename: &str) -> Result<PathBuf, RfdetrInstallError> {
    resolve_rfdetr_asset_for_locale(ENGLISH, filename)
}

pub fn resolve_rfdetr_asset_for_locale(
    locale: &str,
    filename: &str,
) -> Result<PathBuf, RfdetrInstallError> {
    #[cfg(any(debug_assertions, test))]
    let manifest_dir = Some(Path::new(env!("CARGO_MANIFEST_DIR")));
    #[cfg(not(any(debug_assertions, test)))]
    let manifest_dir: Option<&Path> = None;
    resolve_rfdetr_asset_from(
        locale,
        filename,
        manifest_dir,
        std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(Path::to_path_buf)),
    )
}

fn resolve_rfdetr_asset_from(
    locale: &str,
    filename: &str,
    manifest_dir: Option<&Path>,
    executable_parent: Option<PathBuf>,
) -> Result<PathBuf, RfdetrInstallError> {
    if let Some(parent) = executable_parent {
        for ancestor in parent.ancestors().take(2) {
            let candidate = ancestor
                .join("lib/solstone_journal_models/assets/rfdetr")
                .join(filename);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    // Development binaries retain an absolute manifest directory. Release
    // packages must never let a build-host checkout mask a missing payload.
    if let Some(manifest_dir) = manifest_dir {
        for ancestor in manifest_dir.ancestors() {
            let candidate = ancestor.join("core/models/assets/rfdetr").join(filename);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    Err(RfdetrInstallError::new(
        "bundled_payload_missing",
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.install.rfdetr.bundled.missing",
            [("filename", &filename)],
        ),
        65,
    ))
}

#[cfg(any(test, feature = "test-hooks"))]
fn resolve_rfdetr_asset_in(
    locale: &str,
    root: &Path,
    filename: &str,
) -> Result<PathBuf, RfdetrInstallError> {
    let candidate = root.join(filename);
    if candidate.is_file() {
        Ok(candidate)
    } else {
        Err(RfdetrInstallError::new(
            "bundled_payload_missing",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.install.rfdetr.bundled.missing",
                [("filename", &filename)],
            ),
            65,
        ))
    }
}

fn verify(
    locale: &str,
    path: &Path,
    expected: &str,
    size: Option<u64>,
    label: &str,
) -> Result<(), RfdetrInstallError> {
    let metadata = fs::metadata(path).map_err(|_| {
        RfdetrInstallError::new(
            "file_missing",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.install.rfdetr.asset.missing",
                [("label", &label)],
            ),
            65,
        )
    })?;
    if !metadata.is_file() {
        return Err(RfdetrInstallError::new(
            "file_missing",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.install.rfdetr.asset.missing",
                [("label", &label)],
            ),
            65,
        ));
    }
    if let Some(size) = size
        && metadata.len() != size
    {
        return Err(RfdetrInstallError::new(
            "size_mismatch",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.install.rfdetr.size.mismatch",
                [
                    ("label", &label),
                    ("expected", &size),
                    ("actual", &metadata.len()),
                ],
            ),
            65,
        ));
    }
    archive::verify_sha256(path, expected)
        .map(|_| ())
        .map_err(|_| {
            RfdetrInstallError::new(
                "sha256_mismatch",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.install.rfdetr.sha256.mismatch",
                    [("label", &label)],
                ),
                65,
            )
        })
}

fn installed_sidecar_for(key: &str, engine: &EngineSpec, model: &ModelSpec) -> Sidecar {
    Sidecar {
        artifact_key: Some(key.to_owned()),
        engine_version: Some(ENGINE_VERSION.to_owned()),
        engine_sha256: Some(engine.tarball_sha256.to_owned()),
        model_file: Some(MODEL_FILE.to_owned()),
        model_repo: Some(MODEL_REPO.to_owned()),
        model_revision: Some(MODEL_REVISION.to_owned()),
        model_sha256: Some(model.sha256.to_owned()),
        status: "installed".to_owned(),
    }
}

fn write_sidecar(
    journal: &Path,
    record: &RfdetrInstallRecord,
    artifacts: Option<(&str, &EngineSpec, &ModelSpec)>,
) -> Result<(), RfdetrInstallError> {
    let record = match record {
        RfdetrInstallRecord::Installed => {
            let (key, engine, model) = artifacts.expect("installed sidecars have specs");
            installed_sidecar_for(key, engine, model)
        }
        RfdetrInstallRecord::PlatformUnavailable => Sidecar {
            artifact_key: None,
            engine_version: None,
            engine_sha256: None,
            model_file: None,
            model_repo: None,
            model_revision: None,
            model_sha256: None,
            status: "platform_unavailable".to_owned(),
        },
    };
    let path = sidecar_path(journal);
    fs::create_dir_all(path.parent().unwrap())
        .map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))?;
    let mut text = serde_json::to_string_pretty(&record).expect("static rf-detr record serializes");
    text.push('\n');
    atomic_write(&path, text.as_bytes())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), RfdetrInstallError> {
    let tmp = path
        .parent()
        .unwrap()
        .join(format!("tmp{}", uuid::Uuid::new_v4().simple()));
    let result = fs::write(&tmp, bytes).and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result.map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))
}

fn cleanup(journal: &Path, key: &str, model: &ModelSpec) {
    let binary = binary_path(journal, key);
    let _ = fs::remove_file(&binary);
    let _ = fs::remove_file(binary.with_file_name(format!("{BINARY}.tmp")));
    let _ = fs::remove_dir_all(extract_path(journal, key));
    let model_path = model_path(journal);
    if verify(ENGLISH, &model_path, model.sha256, None, MODEL_FILE).is_err() {
        let _ = fs::remove_file(&model_path);
    }
    let _ = fs::remove_file(model_path.with_file_name(format!("{MODEL_FILE}.tmp")));
    let _ = fs::remove_file(sidecar_path(journal));
}

fn find_binary(root: &Path) -> Option<PathBuf> {
    let direct = root.join(BINARY);
    if direct.is_file() {
        return Some(direct);
    }
    for entry in fs::read_dir(root).ok()?.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_binary(&path) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|name| name == BINARY) {
            return Some(path);
        }
    }
    None
}

pub fn check_rfdetr_model(
    journal: &Path,
    os_name: &str,
    arch: &str,
) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
    check_rfdetr_model_in(ENGLISH, journal, os_name, arch)
}

pub fn check_rfdetr_model_in(
    locale: &str,
    journal: &Path,
    os_name: &str,
    arch: &str,
) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
    if rfdetr_uses_package_payload(os_name, arch) {
        return check_windows_package_rfdetr_in(locale);
    }
    let Some(key) = rfdetr_artifact_key(os_name, arch) else {
        return Ok(RfdetrInstallRecord::PlatformUnavailable);
    };
    check_rfdetr_model_with_rows(
        locale,
        journal,
        key,
        engine_spec_in(locale, key)?,
        model_spec(),
    )
}

fn check_windows_package_rfdetr_in(
    locale: &str,
) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
    match super::rfdetr_windows::verified_windows_rfdetr_package_in(locale) {
        Ok(_) => Ok(RfdetrInstallRecord::Installed),
        Err(error) => {
            let reason = match &error {
                super::rfdetr_windows::WindowsRfdetrPackageError::Missing(_) => "file_missing",
                super::rfdetr_windows::WindowsRfdetrPackageError::Invalid(_) => {
                    "integrity_mismatch"
                }
            };
            Err(RfdetrInstallError::new(reason, error.to_string(), 65))
        }
    }
}

fn check_rfdetr_model_with_rows(
    locale: &str,
    journal: &Path,
    key: &str,
    engine: &EngineSpec,
    model: &ModelSpec,
) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
    let path = sidecar_path(journal);
    let text = fs::read_to_string(&path).map_err(|_| {
        RfdetrInstallError::new(
            "sidecar_missing",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.install.rfdetr.sidecar.missing",
                [("path", &path.display())],
            ),
            65,
        )
    })?;
    let stored: Sidecar = serde_json::from_str(&text).map_err(|error| {
        RfdetrInstallError::new(
            "sidecar_invalid",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.install.rfdetr.sidecar.invalid",
                [("path", &path.display()), ("error", &error)],
            ),
            65,
        )
    })?;
    let expected = installed_sidecar_for(key, engine, model);
    if stored.status != expected.status
        || stored.artifact_key != expected.artifact_key
        || stored.engine_version != expected.engine_version
        || stored.engine_sha256 != expected.engine_sha256
        || stored.model_file != expected.model_file
        || stored.model_repo != expected.model_repo
        || stored.model_revision != expected.model_revision
        || stored.model_sha256 != expected.model_sha256
    {
        return Err(RfdetrInstallError::new(
            "sidecar_mismatch",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.install.rfdetr.sidecar.mismatch",
                &[],
            ),
            65,
        ));
    }
    verify(
        locale,
        &binary_path(journal, key),
        engine.binary_sha256,
        None,
        BINARY,
    )?;
    verify(
        locale,
        &model_path(journal),
        model.sha256,
        Some(model.size),
        MODEL_FILE,
    )?;
    Ok(RfdetrInstallRecord::Installed)
}

#[cfg(any(all(test, feature = "full-tests"), feature = "test-hooks"))]
pub(crate) fn check_rfdetr_model_with_artifacts(
    journal: &Path,
    key: &str,
    engine: &EngineSpec,
    model: &ModelSpec,
) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
    check_rfdetr_model_with_rows(ENGLISH, journal, key, engine, model)
}

pub fn install_rfdetr(
    journal: &Path,
    os_name: &str,
    arch: &str,
    force: bool,
) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
    install_rfdetr_in(ENGLISH, journal, os_name, arch, force)
}

pub fn install_rfdetr_in(
    locale: &str,
    journal: &Path,
    os_name: &str,
    arch: &str,
    force: bool,
) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
    install_rfdetr_with_sources(locale, journal, os_name, arch, force, None, None, None)
}

#[allow(clippy::too_many_arguments)]
fn install_rfdetr_with_sources(
    locale: &str,
    journal: &Path,
    os_name: &str,
    arch: &str,
    force: bool,
    report_override: Option<fit_report::FitReport>,
    spec_override: Option<(&EngineSpec, &ModelSpec)>,
    #[cfg(any(test, feature = "test-hooks"))] fixture_assets: Option<&Path>,
    #[cfg(not(any(test, feature = "test-hooks")))] _fixture_assets: Option<&Path>,
) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
    if rfdetr_uses_package_payload(os_name, arch) {
        return check_windows_package_rfdetr_in(locale);
    }
    let Some(key) = rfdetr_artifact_key(os_name, arch) else {
        let record = RfdetrInstallRecord::PlatformUnavailable;
        write_sidecar(journal, &record, None)?;
        log::info!("rf-detr.cpp platform unavailable on {os_name}/{arch}");
        return Ok(record);
    };
    let (engine, model) = match spec_override {
        Some(pair) => pair,
        None => (engine_spec_in(locale, key)?, model_spec()),
    };
    if !force && let Ok(record) = check_rfdetr_model_with_rows(locale, journal, key, engine, model)
    {
        // The check covers bytes, not permissions, so a verified engine may
        // still have lost its execute bits. If they can't be put back, the
        // caller's launch check reports the engine as unrunnable.
        if let Err(error) = archive::make_executable(&binary_path(journal, key)) {
            log::warn!("rf-detr.cpp could not restore execute permission: {error}");
        }
        return Ok(record);
    }
    let report = report_override
        .unwrap_or_else(|| fit_report::build_rfdetr_fit_report_in(locale, journal, os_name, arch));
    let rendered = fit_report::render_fit_report_in(locale, &report);
    if report.overall() == fit_report::FitSeverity::Blocked {
        return Err(RfdetrInstallError::new("host_unfit", rendered, 69));
    }
    if report.overall() == fit_report::FitSeverity::Warning {
        log::warn!("rf-detr.cpp host fit warning:\n{rendered}");
    }
    cleanup(journal, key, model);
    let result = (|| {
        #[cfg(any(test, feature = "test-hooks"))]
        let tarball = match fixture_assets {
            Some(root) => resolve_rfdetr_asset_in(locale, root, engine.filename),
            None => resolve_rfdetr_asset_for_locale(locale, engine.filename),
        }?;
        #[cfg(not(any(test, feature = "test-hooks")))]
        let tarball = resolve_rfdetr_asset_for_locale(locale, engine.filename)?;
        verify(
            locale,
            &tarball,
            engine.tarball_sha256,
            Some(engine.tarball_size),
            engine.filename,
        )?;
        let extract = extract_path(journal, key);
        let _ = fs::remove_dir_all(&extract);
        fs::create_dir_all(&extract)
            .map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))?;
        archive::extract_tar_gz(&tarball, &extract).map_err(|error| {
            let escaped = matches!(error, archive::ArchiveError::PathEscape(_));
            RfdetrInstallError::new(
                if escaped {
                    "archive_path_traversal"
                } else {
                    "extract_failed"
                },
                error.to_string(),
                if escaped { 65 } else { 74 },
            )
        })?;
        let found = find_binary(&extract).ok_or_else(|| {
            RfdetrInstallError::new(
                "binary_missing",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.install.rfdetr.binary.missing",
                    [("binary", &BINARY)],
                ),
                65,
            )
        })?;
        require_expected_member_path(locale, &extract, &found, engine.expected_member_path)?;
        verify(locale, &found, engine.binary_sha256, None, BINARY)?;
        archive::make_executable(&found)
            .map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))?;
        let final_binary = binary_path(journal, key);
        fs::create_dir_all(final_binary.parent().unwrap())
            .map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))?;
        fs::rename(&found, &final_binary)
            .map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))?;
        let _ = fs::remove_dir_all(&extract);
        #[cfg(any(test, feature = "test-hooks"))]
        let bundled_model = match fixture_assets {
            Some(root) => resolve_rfdetr_asset_in(locale, root, MODEL_FILE),
            None => resolve_rfdetr_asset_for_locale(locale, MODEL_FILE),
        }?;
        #[cfg(not(any(test, feature = "test-hooks")))]
        let bundled_model = resolve_rfdetr_asset_for_locale(locale, MODEL_FILE)?;
        verify(
            locale,
            &bundled_model,
            model.sha256,
            Some(model.size),
            MODEL_FILE,
        )?;
        copy_verified(locale, &bundled_model, &model_path(journal), model)?;
        let record = RfdetrInstallRecord::Installed;
        write_sidecar(journal, &record, Some((key, engine, model)))?;
        check_rfdetr_model_with_rows(locale, journal, key, engine, model)?;
        let legacy_engine = root(journal).join("engine");
        if let Err(error) = fs::remove_dir_all(&legacy_engine)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            log::warn!(
                "rf-detr.cpp could not remove legacy engine layout {}: {error}",
                legacy_engine.display()
            );
        }
        Ok(record)
    })();
    if result.is_err() {
        cleanup(journal, key, model);
    }
    result
}

fn require_expected_member_path(
    locale: &str,
    extract: &Path,
    found: &Path,
    expected: Option<&str>,
) -> Result<(), RfdetrInstallError> {
    let Some(expected) = expected else {
        return Ok(());
    };
    let relative = found.strip_prefix(extract).map_err(|error| {
        RfdetrInstallError::new(
            "member_path_mismatch",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.install.rfdetr.member.outside",
                [("error", &error)],
            ),
            65,
        )
    })?;
    let actual = relative.to_string_lossy().replace('\\', "/");
    if actual == expected {
        return Ok(());
    }
    let actual_quoted = format!("{actual:?}");
    let expected_quoted = format!("{expected:?}");
    Err(RfdetrInstallError::new(
        "member_path_mismatch",
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.install.rfdetr.member.mismatch",
            [("actual", &actual_quoted), ("expected", &expected_quoted)],
        ),
        65,
    ))
}

fn copy_verified(
    locale: &str,
    source: &Path,
    destination: &Path,
    model: &ModelSpec,
) -> Result<(), RfdetrInstallError> {
    fs::create_dir_all(destination.parent().unwrap())
        .map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))?;
    let tmp = destination
        .parent()
        .unwrap()
        .join(format!("tmp{}", uuid::Uuid::new_v4().simple()));
    let result = fs::copy(source, &tmp)
        .map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))
        .and_then(|_| verify(locale, &tmp, model.sha256, Some(model.size), MODEL_FILE))
        .and_then(|_| {
            fs::rename(&tmp, destination)
                .map_err(|error| RfdetrInstallError::new("install_failed", error.to_string(), 74))
        });
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};
    use sha2::{Digest, Sha256};

    fn digest(bytes: &[u8]) -> &'static str {
        Box::leak(format!("{:x}", Sha256::digest(bytes)).into_boxed_str())
    }

    fn fixture(binary: &[u8], model: &[u8]) -> (tempfile::TempDir, EngineSpec, ModelSpec) {
        fixture_with_member(binary, model, BINARY)
    }

    fn fixture_with_member(
        binary: &[u8],
        model: &[u8],
        member_path: &str,
    ) -> (tempfile::TempDir, EngineSpec, ModelSpec) {
        let root = tempfile::tempdir().unwrap();
        let archive_path = root.path().join("fixture.tar.gz");
        let file = fs::File::create(&archive_path).unwrap();
        let encoder = GzEncoder::new(file, Compression::default());
        let mut archive = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(binary.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        archive
            .append_data(&mut header, member_path, binary)
            .unwrap();
        archive.into_inner().unwrap().finish().unwrap();
        let archive_bytes = fs::read(&archive_path).unwrap();
        fs::write(root.path().join(MODEL_FILE), model).unwrap();
        (
            root,
            EngineSpec {
                filename: "fixture.tar.gz",
                tarball_sha256: digest(&archive_bytes),
                tarball_size: archive_bytes.len() as u64,
                binary_sha256: digest(binary),
                expected_member_path: None,
            },
            ModelSpec {
                sha256: digest(model),
                size: model.len() as u64,
            },
        )
    }
    fn install_fixture(
        journal: &Path,
        assets: &Path,
        engine: &EngineSpec,
        model: &ModelSpec,
        force: bool,
    ) -> Result<RfdetrInstallRecord, RfdetrInstallError> {
        install_rfdetr_with_sources(
            ENGLISH,
            journal,
            "linux",
            "x86_64",
            force,
            None,
            Some((engine, model)),
            Some(assets),
        )
    }
    #[test]
    fn rfdetr_artifact_keys_select_bundled_specs() {
        assert_eq!(
            rfdetr_artifact_key("darwin", "arm64"),
            Some("macos-metal-arm64")
        );
        assert_eq!(
            rfdetr_artifact_key("linux", "X86_64"),
            Some("linux-cpu-x64")
        );
        assert_eq!(
            rfdetr_artifact_key("linux", "aarch64"),
            Some("linux-cpu-arm64")
        );
        assert_eq!(
            engine_spec("linux-cpu-x64")
                .expect("linux engine spec")
                .tarball_size,
            952_974
        );
        assert!(
            engine_spec("linux-cpu-arm64")
                .expect("linux engine spec")
                .expected_member_path
                .is_none()
        );
    }

    fn compiled_contract(
        slot_id: &'static str,
    ) -> rfdetr_compiled_expectation::CompiledDeliveryContract {
        rfdetr_compiled_expectation::CompiledDeliveryContract {
            delivery_contract_sha256: "delivery-contract",
            slot_id,
            archive_sha256: "signed-archive",
            archive_size: 1_234,
            executable_member_path: "fixture/rfdetr-cli",
            executable_sha256: "signed-executable",
        }
    }

    #[test]
    fn macos_engine_spec_requires_a_compiled_delivery_contract() {
        assert_eq!(
            build_macos_engine_spec(None).unwrap_err().reason_code,
            "compiled_delivery_contract_missing"
        );
        assert_eq!(
            build_macos_engine_spec(Some(compiled_contract("wrong-slot")))
                .unwrap_err()
                .reason_code,
            "compiled_delivery_contract_invalid"
        );

        let spec = build_macos_engine_spec(Some(compiled_contract(MACOS_DELIVERY_SLOT_ID)))
            .expect("valid compiled delivery contract");
        assert_eq!(
            spec.filename,
            "rfdetr-v0.1.0-solpbc.5-bin-macos-metal-arm64.tar.gz"
        );
        assert_eq!(spec.tarball_sha256, "signed-archive");
        assert_eq!(spec.tarball_size, 1_234);
        assert_eq!(spec.binary_sha256, "signed-executable");
        assert_eq!(spec.expected_member_path, Some("fixture/rfdetr-cli"));
    }

    #[test]
    fn macos_install_fails_closed_without_the_compiled_delivery_contract() {
        assert!(
            rfdetr_compiled_expectation::MACOS_DELIVERY_CONTRACT.is_none(),
            "this unit build must use the build-script contract stub"
        );
        let journal = tempfile::tempdir().unwrap();
        assert_eq!(
            check_rfdetr_model(journal.path(), "darwin", "arm64")
                .unwrap_err()
                .reason_code,
            "compiled_delivery_contract_missing"
        );
        assert_eq!(
            install_rfdetr(journal.path(), "darwin", "arm64", false)
                .unwrap_err()
                .reason_code,
            "compiled_delivery_contract_missing"
        );
    }

    #[test]
    fn expected_member_path_refuses_a_different_binary_member() {
        let journal = tempfile::tempdir().unwrap();
        let (assets, mut engine, model) =
            fixture_with_member(b"binary", b"model", "wrong/rfdetr-cli");
        engine.expected_member_path = Some("expected/rfdetr-cli");
        assert_eq!(
            install_fixture(journal.path(), assets.path(), &engine, &model, true)
                .unwrap_err()
                .reason_code,
            "member_path_mismatch"
        );

        engine.expected_member_path = Some("wrong/rfdetr-cli");
        assert_eq!(
            install_fixture(journal.path(), assets.path(), &engine, &model, true)
                .expect("declared member path passes"),
            RfdetrInstallRecord::Installed
        );
    }
    #[test]
    fn unsupported_platform_only_writes_a_sidecar_on_install() {
        let journal = tempfile::tempdir().unwrap();
        assert_eq!(
            check_rfdetr_model(journal.path(), "linux", "mips").unwrap(),
            RfdetrInstallRecord::PlatformUnavailable
        );
        assert!(!sidecar_path(journal.path()).exists());
        assert_eq!(
            install_rfdetr(journal.path(), "linux", "mips", false).unwrap(),
            RfdetrInstallRecord::PlatformUnavailable
        );
        assert!(sidecar_path(journal.path()).is_file());
    }
    #[test]
    fn windows_architectures_use_package_payload_without_writing_cache() {
        let journal = tempfile::tempdir().unwrap();
        let pre_existing = root(journal.path()).join("existing.bin");
        fs::create_dir_all(root(journal.path())).unwrap();
        fs::write(&pre_existing, b"do-not-touch").unwrap();
        let mtime_before = fs::metadata(&pre_existing).unwrap().modified().unwrap();

        // On non-Windows test runners, package verification fails with missing runtime / absent
        for architecture in ["x86_64", "amd64", "arm64", "aarch64"] {
            assert!(rfdetr_uses_package_payload("windows", architecture));
            let check_res = check_rfdetr_model(journal.path(), "windows", architecture);
            assert!(check_res.is_err());
            assert!(!sidecar_path(journal.path()).exists());

            let install_res = install_rfdetr(journal.path(), "windows", architecture, false);
            assert!(install_res.is_err());
            assert!(!sidecar_path(journal.path()).exists());

            let install_force_res = install_rfdetr(journal.path(), "windows", architecture, true);
            assert!(install_force_res.is_err());
            assert!(!sidecar_path(journal.path()).exists());
        }

        // Ensure pre-existing files are untouched
        assert_eq!(fs::read(&pre_existing).unwrap(), b"do-not-touch");
        let mtime_after = fs::metadata(&pre_existing).unwrap().modified().unwrap();
        assert_eq!(mtime_before, mtime_after);
    }
    #[test]
    fn missing_bundled_payload_is_reported() {
        let journal = tempfile::tempdir().unwrap();
        let assets = tempfile::tempdir().unwrap();
        let (_, engine, model) = fixture(b"#!/bin/sh\nexit 0\n", b"model");
        assert_eq!(
            install_fixture(journal.path(), assets.path(), &engine, &model, false)
                .unwrap_err()
                .reason_code,
            "bundled_payload_missing"
        );
    }
    #[test]
    fn resolver_finds_development_and_installed_layouts() {
        let root = tempfile::tempdir().unwrap();
        let development = root.path().join("core/models/assets/rfdetr/fixture");
        fs::create_dir_all(development.parent().unwrap()).unwrap();
        fs::write(&development, b"fixture").unwrap();
        assert_eq!(
            resolve_rfdetr_asset_from(
                ENGLISH,
                "fixture",
                Some(&root.path().join("core/crates/solstone-core-local")),
                None,
            )
            .unwrap(),
            development
        );

        fs::remove_file(&development).unwrap();
        let installed = root
            .path()
            .join("pkg/lib/solstone_journal_models/assets/rfdetr/fixture");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"fixture").unwrap();
        assert_eq!(
            resolve_rfdetr_asset_from(ENGLISH, "fixture", None, Some(root.path().join("pkg/bin")))
                .unwrap(),
            installed
        );

        // A build-host checkout must not mask a missing or wrong release payload.
        fs::write(&development, b"development").unwrap();
        assert_eq!(
            resolve_rfdetr_asset_from(ENGLISH, "fixture", None, Some(root.path().join("pkg/bin")))
                .unwrap(),
            installed
        );

        // Neither checkout nor an ancestor outside the package root resolves in release.
        fs::remove_file(&installed).unwrap();
        let ancestor = root
            .path()
            .join("lib/solstone_journal_models/assets/rfdetr/fixture");
        fs::create_dir_all(ancestor.parent().unwrap()).unwrap();
        fs::write(&ancestor, b"planted").unwrap();
        assert_eq!(
            resolve_rfdetr_asset_from(ENGLISH, "fixture", None, Some(root.path().join("pkg/bin")))
                .unwrap_err()
                .reason_code,
            "bundled_payload_missing"
        );
    }
    #[test]
    fn extracted_binary_digest_mismatch_cleans_install_outputs() {
        let journal = tempfile::tempdir().unwrap();
        let (assets, mut engine, model) = fixture(b"binary", b"model");
        engine.binary_sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        assert_eq!(
            install_fixture(journal.path(), assets.path(), &engine, &model, true)
                .unwrap_err()
                .reason_code,
            "sha256_mismatch"
        );
        assert!(!binary_path(journal.path(), "linux-cpu-x64").exists());
        assert!(!model_path(journal.path()).exists());
    }
    #[test]
    fn blocked_fit_refuses_before_materializing() {
        let journal = tempfile::tempdir().unwrap();
        let (assets, engine, model) = fixture(b"binary", b"model");
        let report = fit_report::build_rfdetr_fit_report_with_free_bytes(
            journal.path(),
            "linux",
            "x86_64",
            Ok(1),
        );
        let error = install_rfdetr_with_sources(
            ENGLISH,
            journal.path(),
            "linux",
            "x86_64",
            false,
            Some(report),
            Some((&engine, &model)),
            Some(assets.path()),
        )
        .unwrap_err();
        assert_eq!(error.reason_code, "host_unfit");
        assert!(!root(journal.path()).exists());
    }
    #[test]
    fn check_rejects_right_size_wrong_bytes() {
        let journal = tempfile::tempdir().unwrap();
        let (assets, engine, model) = fixture(b"#!/bin/sh\nexit 0\n", b"model");
        install_fixture(journal.path(), assets.path(), &engine, &model, false).unwrap();
        fs::write(model_path(journal.path()), b"wrong").unwrap();
        assert_eq!(
            check_rfdetr_model_with_rows(ENGLISH, journal.path(), "linux-cpu-x64", &engine, &model)
                .unwrap_err()
                .reason_code,
            "sha256_mismatch"
        );
    }
    #[cfg(unix)]
    #[test]
    fn an_ordinary_install_restores_execute_permission_after_verification() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let journal = tempfile::tempdir().unwrap();
        let (assets, engine, model) = fixture(b"engine", b"model");
        let install =
            |assets: &Path| install_fixture(journal.path(), assets, &engine, &model, false);
        let program = binary_path(journal.path(), "linux-cpu-x64");
        let mode = || fs::metadata(&program).unwrap().permissions().mode() & 0o777;
        let strip = || fs::set_permissions(&program, fs::Permissions::from_mode(0o644)).unwrap();
        install(assets.path()).unwrap();
        assert_eq!(mode() & 0o111, 0o111);

        let record = || {
            let metadata = fs::metadata(sidecar_path(journal.path())).unwrap();
            (metadata.ino(), metadata.modified().unwrap())
        };
        let (inode, recorded) = (fs::metadata(&program).unwrap().ino(), record());
        strip();
        check_rfdetr_model_with_rows(ENGLISH, journal.path(), "linux-cpu-x64", &engine, &model)
            .unwrap();
        assert_eq!(mode(), 0o644, "a check leaves permissions alone");
        install(assets.path()).unwrap();
        assert_eq!(mode(), 0o755);
        assert_eq!(fs::metadata(&program).unwrap().ino(), inode);
        assert_eq!(record(), recorded, "a verified engine is not reinstalled");

        // Bytes that don't verify are replaced or removed, never made runnable.
        strip();
        fs::write(&program, b"damage").unwrap();
        let error = install_rfdetr_with_sources(
            ENGLISH,
            journal.path(),
            "linux",
            "x86_64",
            false,
            Some(fit_report::build_rfdetr_fit_report_with_free_bytes(
                journal.path(),
                "linux",
                "x86_64",
                Ok(1),
            )),
            Some((&engine, &model)),
            Some(assets.path()),
        )
        .unwrap_err();
        assert_eq!(error.reason_code, "host_unfit");
        assert_eq!(
            (fs::read(&program).unwrap(), mode()),
            (b"damage".to_vec(), 0o644)
        );
        install(assets.path()).unwrap();
        assert_eq!(
            (fs::read(&program).unwrap(), mode()),
            (b"engine".to_vec(), 0o755)
        );

        strip();
        fs::write(&program, b"damage").unwrap();
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(
            install(empty.path()).unwrap_err().reason_code,
            "bundled_payload_missing"
        );
        assert!(!program.exists());
    }

    #[test]
    fn install_check_and_repair_use_bundled_inputs_without_network() {
        let journal = tempfile::tempdir().unwrap();
        let (assets, engine, model) = fixture(
            b"#!/bin/sh\n[ \"$1\" = \"--help\" ] && exit 0\nexit 1\n",
            b"model",
        );
        install_fixture(journal.path(), assets.path(), &engine, &model, false).unwrap();
        fs::write(binary_path(journal.path(), "linux-cpu-x64"), b"broken").unwrap();
        install_fixture(journal.path(), assets.path(), &engine, &model, false).unwrap();
        assert_eq!(
            check_rfdetr_model_with_rows(ENGLISH, journal.path(), "linux-cpu-x64", &engine, &model)
                .unwrap(),
            RfdetrInstallRecord::Installed
        );
    }
}
