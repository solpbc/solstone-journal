// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::ci::{FULL_TESTS_FEATURE, HOST_EXCLUDES, Registry};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::path::Path;
use std::process::Command;

pub const LANDING_PLAN_SCHEMA: &str = "solstone.journal.win-landing-plan.v1";

/// Packages whose library tests spawn `solstone-system-test-child.exe` directly
/// from the target debug directory.
const SYSTEM_TEST_CHILD_CONSUMERS: &[&str] = &[
    "solstone-core-system",
    "solstone-core-backup-web",
    "solstone-core-transcribe",
];

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PrebuildBin {
    pub package: String,
    pub bin: String,
    pub features: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LandingTestRun {
    pub label: String,
    pub package: String,
    pub target_flags: Vec<String>,
    pub features: Vec<String>,
    pub test_threads: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WindowsLandingPlan {
    pub schema: String,
    pub packages: Vec<String>,
    pub needs_ffmpeg: bool,
    pub clippy_features: Vec<String>,
    pub prebuild_bins: Vec<PrebuildBin>,
    pub test_runs: Vec<LandingTestRun>,
}

#[derive(Clone, Debug)]
struct MemberTargets {
    id: String,
    has_lib: bool,
    has_testable_bins: bool,
}

#[derive(Clone, Debug)]
struct ResolveEdge {
    pkg: String,
    normal_or_build: bool,
    dev: bool,
}

pub fn parse_package_list(raw: &str) -> Result<Vec<String>, String> {
    let mut packages = BTreeSet::new();
    for item in raw.split(',') {
        if item.is_empty() {
            return Err(
                "WIN_CI_PACKAGES must be a non-empty comma-separated list of crate names"
                    .to_owned(),
            );
        }
        let bytes = item.as_bytes();
        let valid_first = bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit();
        let valid_rest = bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-' || *b == b'_');
        if !valid_first || !valid_rest {
            return Err(format!(
                "invalid package name {item:?}: expected lowercase letters, digits, '-' or '_'"
            ));
        }
        packages.insert(item.to_owned());
    }
    if packages.is_empty() {
        return Err("at least one package name is required".to_owned());
    }
    Ok(packages.into_iter().collect())
}

pub fn load_workspace_metadata(repo: &Path) -> Result<serde_json::Value, String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .current_dir(repo)
        .args([
            "metadata",
            "--manifest-path",
            "core/Cargo.toml",
            "--locked",
            "--offline",
            "--all-features",
            "--format-version",
            "1",
        ])
        .output()
        .map_err(|error| format!("run cargo metadata for landing plan: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata for landing plan failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("parse cargo metadata JSON: {error}"))
}

pub fn build_landing_plan(
    registry: &Registry,
    metadata: &serde_json::Value,
    requested_packages: &[String],
) -> Result<WindowsLandingPlan, String> {
    if requested_packages.is_empty() {
        return Err("landing plan requires at least one package".to_owned());
    }
    let mut canonical_set = BTreeSet::new();
    for pkg in requested_packages {
        for parsed in parse_package_list(pkg)? {
            canonical_set.insert(parsed);
        }
    }
    let packages: Vec<String> = canonical_set.into_iter().collect();

    let excluded: BTreeSet<&str> = HOST_EXCLUDES.iter().copied().collect();
    let workspace_member_ids: BTreeSet<&str> = metadata["workspace_members"]
        .as_array()
        .ok_or_else(|| "cargo metadata missing workspace_members".to_owned())?
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();

    let mut id_to_name: BTreeMap<String, String> = BTreeMap::new();
    let mut members: BTreeMap<String, MemberTargets> = BTreeMap::new();
    let meta_packages = metadata["packages"]
        .as_array()
        .ok_or_else(|| "cargo metadata missing packages".to_owned())?;
    for pkg in meta_packages {
        let Some(id) = pkg["id"].as_str() else {
            continue;
        };
        let Some(name) = pkg["name"].as_str() else {
            continue;
        };
        id_to_name.insert(id.to_owned(), name.to_owned());
        if !workspace_member_ids.contains(id) {
            continue;
        }
        let mut has_lib = false;
        let mut has_testable_bins = false;
        if let Some(targets) = pkg["targets"].as_array() {
            for target in targets {
                let Some(kinds) = target["kind"].as_array() else {
                    continue;
                };
                let testable = target
                    .get("test")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(true);
                for kind in kinds.iter().filter_map(serde_json::Value::as_str) {
                    if matches!(kind, "lib" | "rlib" | "cdylib" | "staticlib" | "proc-macro")
                        && testable
                    {
                        has_lib = true;
                    } else if kind == "bin" && testable {
                        has_testable_bins = true;
                    }
                }
            }
        }
        members.insert(
            name.to_owned(),
            MemberTargets {
                id: id.to_owned(),
                has_lib,
                has_testable_bins,
            },
        );
    }

    let mut root_ids = Vec::with_capacity(packages.len());
    for pkg in &packages {
        if excluded.contains(pkg.as_str()) {
            return Err(format!(
                "package {pkg} is excluded from default Windows/host CI (ONNX-only crate)"
            ));
        }
        let Some(info) = members.get(pkg) else {
            return Err(format!(
                "package {pkg} is not a workspace member in core/Cargo.toml"
            ));
        };
        root_ids.push(info.id.clone());
    }

    let needs_ffmpeg = detect_needs_ffmpeg(metadata, &id_to_name, &root_ids)?;

    let mut clippy_features_set = BTreeSet::new();
    let mut prebuild_bins = Vec::new();
    if packages
        .iter()
        .any(|pkg| SYSTEM_TEST_CHILD_CONSUMERS.contains(&pkg.as_str()))
    {
        prebuild_bins.push(PrebuildBin {
            package: "solstone-core-system".to_owned(),
            bin: "solstone-system-test-child".to_owned(),
            features: Vec::new(),
        });
    }

    let mut test_runs = Vec::new();
    for pkg in &packages {
        let info = &members[pkg];
        let pkg_suite = registry
            .package_suites
            .iter()
            .find(|suite| suite.package == *pkg);

        let pkg_features = match pkg_suite {
            Some(suite) if suite.runtime == "none" => suite.features.clone(),
            _ => Vec::new(),
        };

        // Match `solstone-ci classified` / `win-ci-clippy.ps1`: include
        // package-qualified features for packages carrying `full-tests`.
        if let Some(suite) = pkg_suite
            && suite.runtime == "none"
            && suite
                .features
                .iter()
                .any(|feature| feature == FULL_TESTS_FEATURE)
        {
            for feature in &suite.features {
                clippy_features_set.insert(format!("{pkg}/{feature}"));
            }
        }

        // Match `windows_suite.rs`: packages with a testable library target run
        // `--lib` only so POSIX-only binary unit tests (e.g. `solstone-core`'s
        // `src/main.rs`) stay aligned with full `make win-host-ci`. Bin-only
        // crates with testable binaries (e.g. `solstone-core-journal-app`) run
        // `--bins`.
        let mut target_flags = Vec::new();
        if info.has_lib {
            target_flags.push("--lib".to_owned());
        } else if info.has_testable_bins {
            target_flags.push("--bins".to_owned());
        }
        if !target_flags.is_empty() {
            test_runs.push(LandingTestRun {
                label: format!("package::{pkg}"),
                package: pkg.clone(),
                target_flags,
                features: pkg_features,
                test_threads: pkg_suite.and_then(|suite| suite.test_threads).unwrap_or(1),
            });
        }

        for suite in &registry.suites {
            if suite.package != *pkg
                || !suite.default_full
                || suite.runtime != "none"
                || !suite.platforms.iter().any(|platform| platform == "windows")
            {
                continue;
            }
            if let Some(policy) = &suite.windows
                && (policy.opt_in.is_some()
                    || policy.satisfaction == "ordinary-owner"
                    || (policy.satisfaction == "receipts" && !policy.body))
            {
                continue;
            }
            test_runs.push(LandingTestRun {
                label: suite.id.clone(),
                package: pkg.clone(),
                target_flags: vec!["--test".to_owned(), suite.target.clone()],
                features: suite.required_features.clone(),
                test_threads: suite.test_threads.unwrap_or(1),
            });
        }
    }

    Ok(WindowsLandingPlan {
        schema: LANDING_PLAN_SCHEMA.to_owned(),
        packages,
        needs_ffmpeg,
        clippy_features: clippy_features_set.into_iter().collect(),
        prebuild_bins,
        test_runs,
    })
}

fn detect_needs_ffmpeg(
    metadata: &serde_json::Value,
    id_to_name: &BTreeMap<String, String>,
    root_ids: &[String],
) -> Result<bool, String> {
    let nodes = metadata["resolve"]["nodes"]
        .as_array()
        .ok_or_else(|| "cargo metadata missing resolve.nodes".to_owned())?;

    let mut graph: BTreeMap<&str, Vec<ResolveEdge>> = BTreeMap::new();
    for node in nodes {
        let Some(id) = node["id"].as_str() else {
            continue;
        };
        let mut edges = Vec::new();
        if let Some(deps) = node["deps"].as_array() {
            for dep in deps {
                let Some(pkg) = dep["pkg"].as_str() else {
                    continue;
                };
                let mut normal_or_build = false;
                let mut dev = false;
                if let Some(kinds) = dep["dep_kinds"].as_array() {
                    if kinds.is_empty() {
                        normal_or_build = true;
                    } else {
                        for kind_obj in kinds {
                            match kind_obj["kind"].as_str() {
                                None | Some("build") => normal_or_build = true,
                                Some("dev") => dev = true,
                                _ => {}
                            }
                        }
                    }
                } else {
                    normal_or_build = true;
                }
                edges.push(ResolveEdge {
                    pkg: pkg.to_owned(),
                    normal_or_build,
                    dev,
                });
            }
        }
        graph.insert(id, edges);
    }

    // Track (pkg_id, allow_dev) so a selected root package B still expands its
    // own dev-dependencies even if another selected root A reaches B via a
    // normal edge first.
    let mut visited: BTreeSet<(String, bool)> = BTreeSet::new();
    let mut queue: VecDeque<(String, bool)> = VecDeque::new();
    for root in root_ids {
        if visited.insert((root.clone(), true)) {
            queue.push_back((root.clone(), true));
        }
    }

    while let Some((current, allow_dev)) = queue.pop_front() {
        if id_to_name.get(&current).map(String::as_str) == Some("ffmpeg-sys-next") {
            return Ok(true);
        }
        if let Some(edges) = graph.get(current.as_str()) {
            for edge in edges {
                if edge.normal_or_build || (allow_dev && edge.dev) {
                    let next = (edge.pkg.clone(), false);
                    if visited.insert(next.clone()) {
                        queue.push_back(next);
                    }
                }
            }
        }
    }

    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "full-tests")]
    use crate::ci::load_registry;

    #[cfg(feature = "full-tests")]
    fn repo_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("core crate has repo root")
            .to_path_buf()
    }

    #[test]
    fn parse_package_list_sorts_dedups_and_rejects_bad_input() {
        assert_eq!(
            parse_package_list("solstone-core-time,solstone-core-journal,solstone-core-time")
                .unwrap(),
            vec!["solstone-core-journal", "solstone-core-time"]
        );
        for bad in [
            "",
            " ",
            "solstone-core,",
            ",solstone-core",
            "BadName",
            "a;b",
        ] {
            assert!(
                parse_package_list(bad).is_err(),
                "expected error for {bad:?}"
            );
        }
    }

    #[test]
    fn ffmpeg_detection_expands_root_dev_deps_even_when_reached_normally_from_another_root() {
        let registry = Registry {
            version: 1,
            sets: vec![],
            areas: vec![],
            platforms: vec![],
            prerequisites: vec![],
            serial_groups: vec![],
            runtimes: vec![],
            timeouts: BTreeMap::new(),
            suites: vec![],
            package_suites: vec![],
            legs: vec![],
        };
        let metadata = serde_json::json!({
            "workspace_members": ["id-a", "id-b"],
            "packages": [
                {"id": "id-a", "name": "pkg-a", "targets": [{"kind": ["lib"]}]},
                {"id": "id-b", "name": "pkg-b", "targets": [{"kind": ["lib"]}]},
                {"id": "id-ff", "name": "ffmpeg-sys-next", "targets": [{"kind": ["lib"]}]}
            ],
            "resolve": {
                "nodes": [
                    {"id": "id-a", "deps": [{"pkg": "id-b", "dep_kinds": [{"kind": null}]}]},
                    {"id": "id-b", "deps": [{"pkg": "id-ff", "dep_kinds": [{"kind": "dev"}]}]},
                    {"id": "id-ff", "deps": []}
                ]
            }
        });
        // Selecting only pkg-a must NOT traverse pkg-b's dev-dep to ffmpeg-sys-next.
        let plan_a = build_landing_plan(&registry, &metadata, &["pkg-a".to_owned()]).unwrap();
        assert!(!plan_a.needs_ffmpeg);
        // Selecting BOTH pkg-a and pkg-b MUST expand pkg-b's dev-dep even though pkg-a reaches pkg-b normally.
        let plan_ab = build_landing_plan(
            &registry,
            &metadata,
            &["pkg-a".to_owned(), "pkg-b".to_owned()],
        )
        .unwrap();
        assert!(plan_ab.needs_ffmpeg);
    }

    #[test]
    fn landing_plan_prefers_lib_over_bins_and_skips_untestable_bins() {
        let registry = Registry {
            version: 1,
            sets: vec![],
            areas: vec![],
            platforms: vec![],
            prerequisites: vec![],
            serial_groups: vec![],
            runtimes: vec![],
            timeouts: BTreeMap::new(),
            suites: vec![],
            package_suites: vec![],
            legs: vec![],
        };
        let metadata = serde_json::json!({
            "workspace_members": ["id-both", "id-bin", "id-notest"],
            "packages": [
                {
                    "id": "id-both",
                    "name": "pkg-both",
                    "targets": [
                        {"kind": ["lib"], "test": true},
                        {"kind": ["bin"], "test": true}
                    ]
                },
                {
                    "id": "id-bin",
                    "name": "pkg-bin",
                    "targets": [
                        {"kind": ["bin"], "test": true}
                    ]
                },
                {
                    "id": "id-notest",
                    "name": "pkg-notest",
                    "targets": [
                        {"kind": ["bin"], "test": false}
                    ]
                }
            ],
            "resolve": {
                "nodes": [
                    {"id": "id-both", "deps": []},
                    {"id": "id-bin", "deps": []},
                    {"id": "id-notest", "deps": []}
                ]
            }
        });
        let plan = build_landing_plan(
            &registry,
            &metadata,
            &[
                "pkg-both".to_owned(),
                "pkg-bin".to_owned(),
                "pkg-notest".to_owned(),
            ],
        )
        .unwrap();
        let both = plan
            .test_runs
            .iter()
            .find(|r| r.label == "package::pkg-both")
            .expect("lib+bin crate emits package run");
        assert_eq!(both.target_flags, vec!["--lib"]);
        let bin_only = plan
            .test_runs
            .iter()
            .find(|r| r.label == "package::pkg-bin")
            .expect("testable bin-only crate emits package run");
        assert_eq!(bin_only.target_flags, vec!["--bins"]);
        assert!(
            !plan
                .test_runs
                .iter()
                .any(|r| r.label == "package::pkg-notest"),
            "bin-only crate with test=false must not emit an empty --bins run"
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn real_suites_landing_plan_handles_bin_only_prebuild_receipts_and_full_tests() {
        let root = repo_root();
        let registry = load_registry(&root.join("core/ci/suites.toml")).unwrap();
        let metadata = load_workspace_metadata(&root).unwrap();

        // Unknown and ONNX-excluded crates fail closed.
        assert!(build_landing_plan(&registry, &metadata, &["does-not-exist".to_owned()]).is_err());
        assert!(
            build_landing_plan(
                &registry,
                &metadata,
                &["solstone-core-speakers-onnx".to_owned()]
            )
            .is_err()
        );

        // Bin-only crate omits --lib and emits --bins.
        let app_plan = build_landing_plan(
            &registry,
            &metadata,
            &["solstone-core-journal-app".to_owned()],
        )
        .unwrap();
        let app_pkg = app_plan
            .test_runs
            .iter()
            .find(|r| r.label == "package::solstone-core-journal-app")
            .expect("journal-app unit test entry");
        assert_eq!(app_pkg.target_flags, vec!["--bins"]);
        assert!(app_pkg.features.contains(&"full-tests".to_owned()));
        assert!(
            app_plan
                .clippy_features
                .contains(&"solstone-core-journal-app/full-tests".to_owned())
        );

        // System crate declares solstone-system-test-child prebuild and omits 0-test body=false receipt suite.
        let sys_plan =
            build_landing_plan(&registry, &metadata, &["solstone-core-system".to_owned()]).unwrap();
        assert!(
            sys_plan
                .prebuild_bins
                .iter()
                .any(|b| b.bin == "solstone-system-test-child")
        );
        assert!(
            !sys_plan
                .test_runs
                .iter()
                .any(|r| r.label == "solstone-core-system::windows_lifecycle_receipt"),
            "0-test body=false receipt suite must not be emitted bare"
        );
        assert!(
            sys_plan
                .test_runs
                .iter()
                .any(|r| r.label == "solstone-core-system::system_provider_runtime")
        );

        // solstone-core runs `--lib` only (matching `windows_suite.rs`), omits
        // 0-test body=false windows_service_capture, and keeps windows_task_readback.
        let core_plan =
            build_landing_plan(&registry, &metadata, &["solstone-core".to_owned()]).unwrap();
        let core_pkg = core_plan
            .test_runs
            .iter()
            .find(|r| r.label == "package::solstone-core")
            .expect("solstone-core unit test entry");
        assert_eq!(core_pkg.target_flags, vec!["--lib"]);
        assert!(
            !core_plan
                .test_runs
                .iter()
                .any(|r| r.label == "solstone-core::windows_service_capture")
        );
        assert!(
            core_plan
                .test_runs
                .iter()
                .any(|r| r.label == "solstone-core::windows_task_readback")
        );

        // Bin-only crate whose bins all have test = false emits no empty --bins test run.
        let sol_bin_plan =
            build_landing_plan(&registry, &metadata, &["solstone-core-sol-bin".to_owned()])
                .unwrap();
        assert!(
            !sol_bin_plan
                .test_runs
                .iter()
                .any(|r| r.label == "package::solstone-core-sol-bin")
        );

        // journal-io includes full-tests despite package_suites.platforms omitting windows,
        // excludes ordinary-owner and opt-in cloud sync, and keeps body=true Windows suites.
        let io_plan = build_landing_plan(
            &registry,
            &metadata,
            &["solstone-core-journal-io".to_owned()],
        )
        .unwrap();
        let io_pkg = io_plan
            .test_runs
            .iter()
            .find(|r| r.label == "package::solstone-core-journal-io")
            .unwrap();
        assert!(io_pkg.features.contains(&"full-tests".to_owned()));
        assert!(
            !io_plan
                .test_runs
                .iter()
                .any(|r| r.label.contains("ordinary_owner"))
        );
        assert!(
            !io_plan
                .test_runs
                .iter()
                .any(|r| r.label.contains("cloud_sync_root"))
        );
        assert!(
            io_plan
                .test_runs
                .iter()
                .any(|r| r.label == "solstone-core-journal-io::windows_create_only")
        );

        // repository-contracts must not falsely require FFmpeg via transitive dev-deps.
        let rc_plan = build_landing_plan(
            &registry,
            &metadata,
            &["solstone-core-repository-contracts".to_owned()],
        )
        .unwrap();
        assert!(!rc_plan.needs_ffmpeg);
        let time_plan =
            build_landing_plan(&registry, &metadata, &["solstone-core-time".to_owned()]).unwrap();
        assert!(!time_plan.needs_ffmpeg);

        // An FFmpeg consumer crate sets needs_ffmpeg = true.
        let audio_plan = build_landing_plan(
            &registry,
            &metadata,
            &["solstone-core-observe-audio".to_owned()],
        )
        .unwrap();
        assert!(audio_plan.needs_ffmpeg);
    }
}
