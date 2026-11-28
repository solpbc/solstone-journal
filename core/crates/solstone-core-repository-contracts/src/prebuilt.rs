// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Unified workspace test prebuilding for `make ci-full`.
//!
//! Invoking `cargo test -p <package>` once per registry entry re-resolves
//! features over each package's narrow transitive graph, recompiling shared
//! workspace and third-party crates dozens of times and serializing parallel
//! CI shards behind Cargo's build-directory lock.
//!
//! `prebuild` compiles the host's default-full test binaries in two unified
//! workspace passes (featured first, default second) during `ci-full-prep-cargo`
//! and writes a provenance-bound manifest under `<target_dir>/ci-prebuilt-tests.json`.
//! `solstone-ci run` verifies every binding field before executing any prebuilt
//! binary directly, falling back to `make` whenever the manifest is absent,
//! stale, or does not cover an entry.

use crate::ci::{HOST_EXCLUDES, Registry, pin_ci_cargo_environment};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const PREBUILT_SCHEMA: &str = "solstone-ci-prebuilt-tests-v1";
pub const PREBUILT_MANIFEST_NAME: &str = "ci-prebuilt-tests.json";
pub const DISABLE_PREBUILT_ENV: &str = "SOLSTONE_CI_NO_PREBUILD";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PrebuiltManifest {
    pub schema: String,
    pub revision: String,
    pub tree: String,
    pub cargo_lock_sha256: String,
    pub suites_toml_sha256: String,
    pub rustc_version: String,
    pub host_os: String,
    pub host_arch: String,
    pub target_dir: PathBuf,
    pub entries: BTreeMap<String, PrebuiltEntry>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PrebuiltEntry {
    pub package: String,
    pub manifest_dir: PathBuf,
    pub package_bins: BTreeMap<String, PathBuf>,
    pub binaries: Vec<PrebuiltBinary>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PrebuiltBinary {
    pub label: String,
    pub executable: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrebuildSummary {
    pub manifest_path: Option<PathBuf>,
    pub cached_entries: usize,
    pub skipped_bin_parity: Vec<String>,
    pub dirty_tree: bool,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum ArtifactTargetKind {
    Lib,
    Bin,
    Test,
}

#[derive(Clone, Debug)]
struct CompiledArtifact {
    src_path: PathBuf,
    executable: PathBuf,
}

#[derive(Default)]
struct PassArtifacts {
    tests: BTreeMap<(String, ArtifactTargetKind, String), CompiledArtifact>,
    bin_features: BTreeMap<(String, String), Vec<String>>,
}

#[derive(Debug)]
struct WorkspacePackageInfo {
    manifest_dir: PathBuf,
    default_features: BTreeSet<String>,
    bins: Vec<(String, bool)>,
}

struct WorkspacePackages {
    id_to_name: BTreeMap<String, String>,
    packages: BTreeMap<String, WorkspacePackageInfo>,
}

#[derive(Debug, PartialEq, Eq)]
struct ExpectedBinding {
    revision: String,
    tree: String,
    cargo_lock_sha256: String,
    suites_toml_sha256: String,
    rustc_version: String,
    host_os: String,
    host_arch: String,
    target_dir: PathBuf,
}

pub fn target_dir_for(repo: &Path) -> PathBuf {
    match env::var_os("CARGO_TARGET_DIR") {
        Some(value) if !value.is_empty() => {
            let path = PathBuf::from(value);
            if path.is_absolute() {
                path
            } else {
                repo.join(path)
            }
        }
        _ => repo.join("core/target"),
    }
}

pub fn manifest_path(repo: &Path) -> PathBuf {
    target_dir_for(repo).join(PREBUILT_MANIFEST_NAME)
}

fn canonical_or_clean(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn relative_to_repo(repo: &Path, path: &Path) -> PathBuf {
    let canonical_repo = canonical_or_clean(repo);
    let canonical_path = canonical_or_clean(path);
    canonical_path
        .strip_prefix(&canonical_repo)
        .or_else(|_| path.strip_prefix(repo))
        .map_or_else(|_| path.to_path_buf(), Path::to_path_buf)
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

fn command_stdout(repo: &Path, program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|error| format!("start {program}: {error}"))?;
    if !output.status.success() {
        return Err(format!("{program} {} failed", args.join(" ")));
    }
    String::from_utf8(output.stdout)
        .map(|value| value.trim().to_owned())
        .map_err(|error| format!("decode {program} output: {error}"))
}

fn expected_binding(repo: &Path, revision: Option<&str>) -> Result<ExpectedBinding, String> {
    let revision = match revision {
        Some(rev) => rev.to_owned(),
        None => command_stdout(repo, "git", &["rev-parse", "HEAD"])?,
    };
    let tree = command_stdout(repo, "git", &["rev-parse", "HEAD^{tree}"])?;
    let cargo_lock_sha256 = sha256_file(&repo.join("core/Cargo.lock"))?;
    let suites_toml_sha256 = sha256_file(&repo.join("core/ci/suites.toml"))?;
    let rustc_version = command_stdout(repo, "rustc", &["--version"])?;
    let target_dir = canonical_or_clean(&target_dir_for(repo));
    Ok(ExpectedBinding {
        revision,
        tree,
        cargo_lock_sha256,
        suites_toml_sha256,
        rustc_version,
        host_os: env::consts::OS.to_owned(),
        host_arch: env::consts::ARCH.to_owned(),
        target_dir,
    })
}

fn verify_binding(manifest: &PrebuiltManifest, expected: &ExpectedBinding) -> Result<(), String> {
    if manifest.schema != PREBUILT_SCHEMA {
        return Err(format!("unexpected schema {:?}", manifest.schema));
    }
    if manifest.revision != expected.revision {
        return Err(format!(
            "revision mismatch ({} != {})",
            manifest.revision, expected.revision
        ));
    }
    if manifest.tree != expected.tree {
        return Err("tree mismatch".to_owned());
    }
    if manifest.cargo_lock_sha256 != expected.cargo_lock_sha256 {
        return Err("core/Cargo.lock digest mismatch".to_owned());
    }
    if manifest.suites_toml_sha256 != expected.suites_toml_sha256 {
        return Err("core/ci/suites.toml digest mismatch".to_owned());
    }
    if manifest.rustc_version != expected.rustc_version {
        return Err("rustc version mismatch".to_owned());
    }
    if manifest.host_os != expected.host_os || manifest.host_arch != expected.host_arch {
        return Err("host platform mismatch".to_owned());
    }
    if manifest.target_dir != expected.target_dir {
        return Err("target directory mismatch".to_owned());
    }
    Ok(())
}

/// Load and verify the prebuilt test manifest for `repo` at `revision`.
/// Returns `Ok(None)` when disabled, absent, or invalidated by source/toolchain drift.
pub fn load_verified_manifest(
    repo: &Path,
    revision: &str,
) -> Result<Option<(PrebuiltManifest, PathBuf)>, String> {
    if env::var_os(DISABLE_PREBUILT_ENV).is_some_and(|v| v == "1") {
        return Ok(None);
    }
    let path = manifest_path(repo);
    if !path.is_file() {
        return Ok(None);
    }
    if is_dirty_tree(repo)? {
        println!(
            "solstone-ci: working tree has uncommitted changes; skipping prebuilt test manifest"
        );
        return Ok(None);
    }
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!(
                "solstone-ci: ignoring unreadable prebuilt manifest {}: {error}",
                path.display()
            );
            return Ok(None);
        }
    };
    let manifest: PrebuiltManifest = match serde_json::from_slice(&bytes) {
        Ok(manifest) => manifest,
        Err(error) => {
            println!(
                "solstone-ci: ignoring invalid prebuilt manifest {}: {error}",
                path.display()
            );
            return Ok(None);
        }
    };
    let expected = expected_binding(repo, Some(revision))?;
    if let Err(reason) = verify_binding(&manifest, &expected) {
        println!("solstone-ci: prebuilt test manifest stale ({reason}); falling back to Cargo");
        return Ok(None);
    }
    Ok(Some((manifest, path)))
}

fn is_dirty_tree(repo: &Path) -> Result<bool, String> {
    let output = Command::new("git")
        .args(["status", "--porcelain=v1", "--untracked-files=normal"])
        .current_dir(repo)
        .output()
        .map_err(|error| format!("inspect git status before prebuild: {error}"))?;
    if !output.status.success() {
        return Err("git status failed before prebuild".to_owned());
    }
    Ok(!output.stdout.is_empty())
}

fn expand_default_features(
    features: &serde_json::Map<String, serde_json::Value>,
) -> BTreeSet<String> {
    let mut expanded = BTreeSet::new();
    let mut stack = Vec::new();
    if let Some(defaults) = features
        .get("default")
        .and_then(serde_json::Value::as_array)
    {
        expanded.insert("default".to_owned());
        for value in defaults {
            if let Some(name) = value.as_str() {
                stack.push(name.to_owned());
            }
        }
    }
    while let Some(name) = stack.pop() {
        if !expanded.insert(name.clone()) {
            continue;
        }
        if let Some(sub) = features.get(&name).and_then(serde_json::Value::as_array) {
            for value in sub {
                if let Some(child) = value.as_str()
                    && features.contains_key(child)
                {
                    stack.push(child.to_owned());
                }
            }
        }
    }
    expanded
}

fn load_workspace_packages(repo: &Path) -> Result<WorkspacePackages, String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .args([
            "metadata",
            "--no-deps",
            "--locked",
            "--offline",
            "--format-version",
            "1",
            "--manifest-path",
            "core/Cargo.toml",
        ])
        .current_dir(repo)
        .output()
        .map_err(|error| format!("start cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("parse cargo metadata: {error}"))?;
    let mut id_to_name = BTreeMap::new();
    let mut packages = BTreeMap::new();
    for pkg in metadata["packages"]
        .as_array()
        .ok_or("cargo metadata lacks packages")?
    {
        let id = pkg["id"].as_str().ok_or("package lacks id")?.to_owned();
        let name = pkg["name"].as_str().ok_or("package lacks name")?.to_owned();
        let manifest_path = PathBuf::from(
            pkg["manifest_path"]
                .as_str()
                .ok_or("package lacks manifest_path")?,
        );
        let manifest_dir = relative_to_repo(
            repo,
            manifest_path
                .parent()
                .ok_or("package manifest_path lacks parent")?,
        );
        let default_features = pkg["features"]
            .as_object()
            .map(expand_default_features)
            .unwrap_or_default();
        let mut bins = Vec::new();
        if let Some(targets) = pkg["targets"].as_array() {
            for target in targets {
                let is_bin = target["kind"]
                    .as_array()
                    .is_some_and(|kinds| kinds.iter().any(|kind| kind == "bin"));
                if is_bin && let Some(bin_name) = target["name"].as_str() {
                    let has_req_features = target["required-features"]
                        .as_array()
                        .is_some_and(|req| !req.is_empty());
                    bins.push((bin_name.to_owned(), has_req_features));
                }
            }
        }
        id_to_name.insert(id, name.clone());
        packages.insert(
            name,
            WorkspacePackageInfo {
                manifest_dir,
                default_features,
                bins,
            },
        );
    }
    Ok(WorkspacePackages {
        id_to_name,
        packages,
    })
}

fn parse_cargo_json_artifacts(
    stdout: &str,
    id_to_name: &BTreeMap<String, String>,
) -> Result<PassArtifacts, String> {
    let mut out = PassArtifacts::default();
    let mut finished_ok = false;
    for line in stdout.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('{') {
            continue;
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) else {
            continue;
        };
        if value["reason"] == "build-finished" {
            if value["success"] == true {
                finished_ok = true;
            }
            continue;
        }
        if value["reason"] != "compiler-artifact" {
            continue;
        }
        let Some(executable) = value["executable"].as_str().filter(|path| !path.is_empty()) else {
            continue;
        };
        let Some(package_id) = value["package_id"].as_str() else {
            continue;
        };
        let Some(package_name) = id_to_name.get(package_id) else {
            continue;
        };
        let Some(target_name) = value["target"]["name"].as_str() else {
            continue;
        };
        let Some(src_path) = value["target"]["src_path"].as_str() else {
            continue;
        };
        let kinds = value["target"]["kind"]
            .as_array()
            .map(|array| {
                array
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let is_test_profile = value["profile"]["test"] == true;
        if is_test_profile {
            let kind = if kinds.contains(&"test") {
                Some(ArtifactTargetKind::Test)
            } else if kinds
                .iter()
                .any(|k| matches!(*k, "lib" | "rlib" | "cdylib" | "staticlib" | "proc-macro"))
            {
                Some(ArtifactTargetKind::Lib)
            } else if kinds.contains(&"bin") {
                Some(ArtifactTargetKind::Bin)
            } else {
                None
            };
            if let Some(kind) = kind {
                out.tests.insert(
                    (package_name.clone(), kind, target_name.to_owned()),
                    CompiledArtifact {
                        src_path: PathBuf::from(src_path),
                        executable: PathBuf::from(executable),
                    },
                );
            }
        } else if kinds.contains(&"bin") {
            let mut features = value["features"]
                .as_array()
                .map(|array| {
                    array
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(ToOwned::to_owned)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            features.sort();
            features.dedup();
            out.bin_features
                .insert((package_name.clone(), target_name.to_owned()), features);
        }
    }
    if !finished_ok {
        return Err("Cargo prebuild JSON stream did not report build-finished success".to_owned());
    }
    Ok(out)
}

fn run_cargo_test_no_run(
    repo: &Path,
    features: &[String],
    id_to_name: &BTreeMap<String, String>,
) -> Result<PassArtifacts, String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    pin_ci_cargo_environment(&mut command);
    command
        .current_dir(repo)
        .env("CARGO_NET_OFFLINE", "true")
        .args(["test", "--manifest-path", "core/Cargo.toml", "--workspace"]);
    for excluded in HOST_EXCLUDES {
        command.args(["--exclude", excluded]);
    }
    if !features.is_empty() {
        command.args(["--features", &features.join(" ")]);
    }
    command.args([
        "--lib",
        "--bins",
        "--tests",
        "--no-run",
        "--locked",
        "--offline",
        "--message-format=json",
    ]);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::inherit());
    let output = command
        .output()
        .map_err(|error| format!("start cargo test --no-run prebuild: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo test --no-run prebuild failed with status {}",
            output.status
        ));
    }
    let stdout = String::from_utf8(output.stdout)
        .map_err(|error| format!("decode cargo JSON output: {error}"))?;
    parse_cargo_json_artifacts(&stdout, id_to_name)
}

fn run_cargo_build_workspace(repo: &Path) -> Result<(), String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    pin_ci_cargo_environment(&mut command);
    command
        .current_dir(repo)
        .env("CARGO_NET_OFFLINE", "true")
        .args(["build", "--manifest-path", "core/Cargo.toml", "--workspace"]);
    for excluded in HOST_EXCLUDES {
        command.args(["--exclude", excluded]);
    }
    command.args(["--locked", "--offline"]);
    command.stdin(Stdio::null());
    let status = command
        .status()
        .map_err(|error| format!("start cargo build workspace: {error}"))?;
    if !status.success() {
        return Err(format!("cargo build workspace failed with status {status}"));
    }
    Ok(())
}

fn contains_token(haystack: &str, needle: &str) -> bool {
    let mut offset = 0;
    while let Some(found) = haystack[offset..].find(needle) {
        let start = offset + found;
        let end = start + needle.len();
        let before_ok = start == 0
            || !haystack[..start]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
        let after_ok = end == haystack.len()
            || !haystack[end..]
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
        if before_ok && after_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

fn dir_rs_mentions_bin_exe(dir: &Path, bin_name: &str) -> bool {
    let needle = format!("CARGO_BIN_EXE_{bin_name}");
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if dir_rs_mentions_bin_exe(&path, bin_name) {
                return true;
            }
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs")
            && fs::read_to_string(&path).is_ok_and(|text| contains_token(&text, &needle))
        {
            return true;
        }
    }
    false
}

fn features_satisfied_by_defaults(required: &[String], defaults: &BTreeSet<String>) -> bool {
    required.iter().all(|feature| defaults.contains(feature))
}

fn format_running_label(repo: &Path, kind: ArtifactTargetKind, src_path: &Path) -> String {
    let rel = relative_to_repo(repo, src_path)
        .to_string_lossy()
        .replace('\\', "/");
    match kind {
        ArtifactTargetKind::Lib | ArtifactTargetKind::Bin => format!("unittests {rel}"),
        ArtifactTargetKind::Test => rel,
    }
}

fn collect_package_bins(
    repo: &Path,
    target_dir: &Path,
    pkg_info: &WorkspacePackageInfo,
) -> BTreeMap<String, PathBuf> {
    let debug_dir = target_dir.join("debug");
    let mut map = BTreeMap::new();
    for (bin_name, _) in &pkg_info.bins {
        let candidate = debug_dir.join(bin_name);
        if candidate.is_file() {
            map.insert(bin_name.clone(), relative_to_repo(repo, &candidate));
        }
    }
    map
}

/// Build unified workspace test binaries and write `<target_dir>/ci-prebuilt-tests.json`
/// when the checkout is clean.
pub fn prebuild(repo: &Path, registry: &Registry) -> Result<PrebuildSummary, String> {
    let current_os = env::consts::OS;
    let dirty = is_dirty_tree(repo)?;
    let WorkspacePackages {
        id_to_name,
        packages,
    } = load_workspace_packages(repo)?;

    let excluded_set: BTreeSet<&str> = HOST_EXCLUDES.iter().copied().collect();

    // Collect every Pass 2 feature pair from non-ONNX default_full entries on this OS.
    let mut pass2_features = BTreeSet::new();
    let mut pass1_suites = Vec::new();
    let mut pass2_suites = Vec::new();
    let mut pass1_pkgs = Vec::new();
    let mut pass2_pkgs = Vec::new();

    for suite in &registry.suites {
        if !suite.default_full
            || suite.runtime != "none"
            || excluded_set.contains(suite.package.as_str())
            || !suite
                .platforms
                .iter()
                .any(|platform| platform == current_os)
        {
            continue;
        }
        let Some(pkg_info) = packages.get(&suite.package) else {
            continue;
        };
        if features_satisfied_by_defaults(&suite.required_features, &pkg_info.default_features) {
            pass1_suites.push(suite);
        } else {
            for feature in &suite.required_features {
                if !pkg_info.default_features.contains(feature) {
                    pass2_features.insert(format!("{}/{feature}", suite.package));
                }
            }
            pass2_suites.push(suite);
        }
    }

    for pkg_suite in &registry.package_suites {
        if !pkg_suite.default_full
            || pkg_suite.runtime != "none"
            || excluded_set.contains(pkg_suite.package.as_str())
            || !pkg_suite
                .platforms
                .iter()
                .any(|platform| platform == current_os)
        {
            continue;
        }
        let Some(pkg_info) = packages.get(&pkg_suite.package) else {
            continue;
        };
        if features_satisfied_by_defaults(&pkg_suite.features, &pkg_info.default_features) {
            pass1_pkgs.push(pkg_suite);
        } else {
            for feature in &pkg_suite.features {
                if !pkg_info.default_features.contains(feature) {
                    pass2_features.insert(format!("{}/{feature}", pkg_suite.package));
                }
            }
            pass2_pkgs.push(pkg_suite);
        }
    }

    let manifest_file = manifest_path(repo);

    if dirty {
        // Still warm the default workspace test binaries for developer setup,
        // but never leave a prebuild manifest bound to a dirty worktree.
        let _ = fs::remove_file(&manifest_file);
        let _ = run_cargo_test_no_run(repo, &[], &id_to_name)?;
        run_cargo_build_workspace(repo)?;
        return Ok(PrebuildSummary {
            manifest_path: None,
            cached_entries: 0,
            skipped_bin_parity: Vec::new(),
            dirty_tree: true,
        });
    }

    // Run Pass 2 (featured) first so Pass 1 (default) and the final workspace
    // build leave every unconditional `target/debug/<bin>` in its clean
    // default-feature production state while keeping feature-gated test bins
    // and hashed `deps/<test>-<hash>` executables intact.
    let pass2_feature_list: Vec<String> = pass2_features.into_iter().collect();
    let pass2 = if !pass2_feature_list.is_empty() {
        run_cargo_test_no_run(repo, &pass2_feature_list, &id_to_name)?
    } else {
        PassArtifacts::default()
    };
    let pass1 = run_cargo_test_no_run(repo, &[], &id_to_name)?;
    run_cargo_build_workspace(repo)?;

    let target_dir = target_dir_for(repo);
    let mut entries = BTreeMap::new();
    let mut skipped_bin_parity = Vec::new();

    // Index packages whose unconditional binary artifact changed between Pass 2
    // and Pass 1 AND whose tests/ directory references CARGO_BIN_EXE_<bin>.
    let mut bin_parity_packages = BTreeSet::new();
    for (pkg_name, pkg_info) in &packages {
        let tests_dir = repo.join(&pkg_info.manifest_dir).join("tests");
        for (bin_name, has_req_features) in &pkg_info.bins {
            if *has_req_features {
                continue;
            }
            let key = (pkg_name.clone(), bin_name.clone());
            if let (Some(p1), Some(p2)) =
                (pass1.bin_features.get(&key), pass2.bin_features.get(&key))
                && p1 != p2
                && dir_rs_mentions_bin_exe(&tests_dir, bin_name)
            {
                bin_parity_packages.insert(pkg_name.clone());
                break;
            }
        }
    }

    // Populate Pass 1 suites.
    for suite in pass1_suites {
        let Some(pkg_info) = packages.get(&suite.package) else {
            continue;
        };
        let key = (
            suite.package.clone(),
            ArtifactTargetKind::Test,
            suite.target.clone(),
        );
        let Some(artifact) = pass1.tests.get(&key) else {
            continue;
        };
        if !artifact.executable.is_file() {
            continue;
        }
        entries.insert(
            suite.id.clone(),
            PrebuiltEntry {
                package: suite.package.clone(),
                manifest_dir: pkg_info.manifest_dir.clone(),
                package_bins: collect_package_bins(repo, &target_dir, pkg_info),
                binaries: vec![PrebuiltBinary {
                    label: format_running_label(repo, ArtifactTargetKind::Test, &artifact.src_path),
                    executable: relative_to_repo(repo, &artifact.executable),
                }],
            },
        );
    }

    // Populate Pass 2 suites (skipping any package with unconditional bin-feature drift).
    for suite in pass2_suites {
        if bin_parity_packages.contains(&suite.package) {
            skipped_bin_parity.push(suite.id.clone());
            continue;
        }
        let Some(pkg_info) = packages.get(&suite.package) else {
            continue;
        };
        let key = (
            suite.package.clone(),
            ArtifactTargetKind::Test,
            suite.target.clone(),
        );
        let Some(artifact) = pass2.tests.get(&key) else {
            continue;
        };
        if !artifact.executable.is_file() {
            continue;
        }
        entries.insert(
            suite.id.clone(),
            PrebuiltEntry {
                package: suite.package.clone(),
                manifest_dir: pkg_info.manifest_dir.clone(),
                package_bins: collect_package_bins(repo, &target_dir, pkg_info),
                binaries: vec![PrebuiltBinary {
                    label: format_running_label(repo, ArtifactTargetKind::Test, &artifact.src_path),
                    executable: relative_to_repo(repo, &artifact.executable),
                }],
            },
        );
    }

    // Populate Pass 1 and Pass 2 package suites (lib + bin harnesses in deterministic order).
    let insert_pkg_suites = |entries: &mut BTreeMap<String, PrebuiltEntry>,
                             list: &[&crate::ci::PackageSuite],
                             artifacts: &PassArtifacts| {
        for pkg_suite in list {
            let Some(pkg_info) = packages.get(&pkg_suite.package) else {
                continue;
            };
            let mut binaries = Vec::new();
            for ((pkg, kind, _target_name), artifact) in &artifacts.tests {
                if pkg != &pkg_suite.package {
                    continue;
                }
                if !matches!(kind, ArtifactTargetKind::Lib | ArtifactTargetKind::Bin) {
                    continue;
                }
                if !artifact.executable.is_file() {
                    continue;
                }
                binaries.push(PrebuiltBinary {
                    label: format_running_label(repo, *kind, &artifact.src_path),
                    executable: relative_to_repo(repo, &artifact.executable),
                });
            }
            if binaries.is_empty() {
                continue;
            }
            entries.insert(
                pkg_suite.id.clone(),
                PrebuiltEntry {
                    package: pkg_suite.package.clone(),
                    manifest_dir: pkg_info.manifest_dir.clone(),
                    package_bins: collect_package_bins(repo, &target_dir, pkg_info),
                    binaries,
                },
            );
        }
    };
    insert_pkg_suites(&mut entries, &pass1_pkgs, &pass1);
    insert_pkg_suites(&mut entries, &pass2_pkgs, &pass2);

    let binding = expected_binding(repo, None)?;
    let cached_entries = entries.len();
    let manifest = PrebuiltManifest {
        schema: PREBUILT_SCHEMA.to_owned(),
        revision: binding.revision,
        tree: binding.tree,
        cargo_lock_sha256: binding.cargo_lock_sha256,
        suites_toml_sha256: binding.suites_toml_sha256,
        rustc_version: binding.rustc_version,
        host_os: binding.host_os,
        host_arch: binding.host_arch,
        target_dir: binding.target_dir,
        entries,
    };

    if let Some(parent) = manifest_file.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("create {}: {error}", parent.display()))?;
    }
    let tmp_path = manifest_file.with_extension(format!("json.tmp.{}", std::process::id()));
    let json = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| format!("serialize prebuilt manifest: {error}"))?;
    fs::write(&tmp_path, json).map_err(|error| format!("write {}: {error}", tmp_path.display()))?;
    fs::rename(&tmp_path, &manifest_file)
        .map_err(|error| format!("publish {}: {error}", manifest_file.display()))?;

    Ok(PrebuildSummary {
        manifest_path: Some(manifest_file),
        cached_entries,
        skipped_bin_parity,
        dirty_tree: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_binding() -> ExpectedBinding {
        ExpectedBinding {
            revision: "rev-1".to_owned(),
            tree: "tree-1".to_owned(),
            cargo_lock_sha256: "lock-1".to_owned(),
            suites_toml_sha256: "suites-1".to_owned(),
            rustc_version: "rustc 1.97.0".to_owned(),
            host_os: "linux".to_owned(),
            host_arch: "x86_64".to_owned(),
            target_dir: PathBuf::from("/repo/core/target"),
        }
    }

    fn sample_manifest() -> PrebuiltManifest {
        let b = sample_binding();
        PrebuiltManifest {
            schema: PREBUILT_SCHEMA.to_owned(),
            revision: b.revision,
            tree: b.tree,
            cargo_lock_sha256: b.cargo_lock_sha256,
            suites_toml_sha256: b.suites_toml_sha256,
            rustc_version: b.rustc_version,
            host_os: b.host_os,
            host_arch: b.host_arch,
            target_dir: b.target_dir,
            entries: BTreeMap::new(),
        }
    }

    #[test]
    fn binding_verification_accepts_exact_match_and_rejects_every_drift() {
        let expected = sample_binding();
        let manifest = sample_manifest();
        assert_eq!(verify_binding(&manifest, &expected), Ok(()));

        let mut bad_schema = manifest.clone();
        bad_schema.schema = "other".to_owned();
        assert!(verify_binding(&bad_schema, &expected).is_err());

        let mut bad_rev = manifest.clone();
        bad_rev.revision = "rev-2".to_owned();
        assert!(verify_binding(&bad_rev, &expected).is_err());

        let mut bad_tree = manifest.clone();
        bad_tree.tree = "tree-2".to_owned();
        assert!(verify_binding(&bad_tree, &expected).is_err());

        let mut bad_lock = manifest.clone();
        bad_lock.cargo_lock_sha256 = "lock-2".to_owned();
        assert!(verify_binding(&bad_lock, &expected).is_err());

        let mut bad_suites = manifest.clone();
        bad_suites.suites_toml_sha256 = "suites-2".to_owned();
        assert!(verify_binding(&bad_suites, &expected).is_err());

        let mut bad_rustc = manifest.clone();
        bad_rustc.rustc_version = "rustc 1.98.0".to_owned();
        assert!(verify_binding(&bad_rustc, &expected).is_err());

        let mut bad_target = manifest.clone();
        bad_target.target_dir = PathBuf::from("/other/target");
        assert!(verify_binding(&bad_target, &expected).is_err());
    }

    #[test]
    fn token_matcher_respects_identifier_boundaries() {
        assert!(contains_token(
            r#"env!("CARGO_BIN_EXE_solstone-core")"#,
            "CARGO_BIN_EXE_solstone-core"
        ));
        assert!(
            !contains_token(
                r#"env!("CARGO_BIN_EXE_solstone-distribution-fixture")"#,
                "CARGO_BIN_EXE_solstone-distribution"
            ),
            "prefix of a longer binary name must not match"
        );
    }

    #[test]
    fn cargo_json_parser_separates_test_harnesses_from_bins() {
        let ids = BTreeMap::from([("id-a".to_owned(), "pkg-a".to_owned())]);
        let json = [
            serde_json::json!({
                "reason": "compiler-artifact",
                "package_id": "id-a",
                "target": {"kind": ["lib"], "name": "pkg_a", "src_path": "/repo/core/crates/pkg-a/src/lib.rs"},
                "profile": {"test": true},
                "executable": "/repo/core/target/debug/deps/pkg_a-abc123"
            })
            .to_string(),
            serde_json::json!({
                "reason": "compiler-artifact",
                "package_id": "id-a",
                "target": {"kind": ["test"], "name": "api", "src_path": "/repo/core/crates/pkg-a/tests/api.rs"},
                "profile": {"test": true},
                "executable": "/repo/core/target/debug/deps/api-def456"
            })
            .to_string(),
            serde_json::json!({
                "reason": "compiler-artifact",
                "package_id": "id-a",
                "target": {"kind": ["bin"], "name": "pkg-a-bin", "src_path": "/repo/core/crates/pkg-a/src/main.rs"},
                "profile": {"test": false},
                "features": ["test-hooks", "full-tests"],
                "executable": "/repo/core/target/debug/pkg-a-bin"
            })
            .to_string(),
            serde_json::json!({"reason": "build-finished", "success": true}).to_string(),
        ]
        .join("\n");

        let parsed = parse_cargo_json_artifacts(&json, &ids).expect("parse artifacts");
        assert_eq!(
            parsed
                .tests
                .get(&(
                    "pkg-a".to_owned(),
                    ArtifactTargetKind::Lib,
                    "pkg_a".to_owned()
                ))
                .map(|a| a.executable.as_path()),
            Some(Path::new("/repo/core/target/debug/deps/pkg_a-abc123"))
        );
        assert_eq!(
            parsed
                .tests
                .get(&(
                    "pkg-a".to_owned(),
                    ArtifactTargetKind::Test,
                    "api".to_owned()
                ))
                .map(|a| a.executable.as_path()),
            Some(Path::new("/repo/core/target/debug/deps/api-def456"))
        );
        assert_eq!(
            parsed
                .bin_features
                .get(&("pkg-a".to_owned(), "pkg-a-bin".to_owned()))
                .map(Vec::as_slice),
            Some(&["full-tests".to_owned(), "test-hooks".to_owned()][..])
        );
    }

    #[test]
    fn cargo_json_parser_rejects_missing_build_finished() {
        let ids = BTreeMap::new();
        assert!(parse_cargo_json_artifacts("", &ids).is_err());
        assert!(
            parse_cargo_json_artifacts(r#"{"reason":"build-finished","success":false}"#, &ids)
                .is_err()
        );
    }

    #[test]
    fn default_feature_expansion_follows_local_features() {
        let features: serde_json::Map<String, serde_json::Value> =
            serde_json::from_value(serde_json::json!({
                "default": ["host"],
                "host": ["client", "dep:axum"],
                "client": ["dep:ureq"],
                "test-hooks": []
            }))
            .unwrap();
        let expanded = expand_default_features(&features);
        assert!(expanded.contains("default"));
        assert!(expanded.contains("host"));
        assert!(expanded.contains("client"));
        assert!(!expanded.contains("dep:axum"));
        assert!(!expanded.contains("test-hooks"));
    }
}
