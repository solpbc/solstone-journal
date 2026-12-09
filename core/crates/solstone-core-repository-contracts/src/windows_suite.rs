// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::ci::{Registry, Suite};

pub const WINDOWS_COVERAGE_SCHEMA: &str = "solstone.journal.win-suite-coverage.v1";
pub const OWNER_RAIL_LEASE_SCHEMA: &str = "solstone.journal.win-owner-rail.lease.v1";
pub const OWNER_RAIL_RESULT_SCHEMA: &str = "solstone.journal.win-owner-rail.result.v1";

const KNOWN_REQUIRES: &[&str] = &[
    "native-restic",
    "native-rclone",
    "cloud-files-api",
    "onnx-runtime",
    "rfdetr-pin",
];

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WindowsPolicy {
    pub satisfaction: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opt_in: Option<WindowsOptIn>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marker_patterns: Vec<String>,
    #[serde(default)]
    pub body: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tests: Vec<WindowsReceiptTest>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unlaunched: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acknowledgement: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WindowsOptIn {
    pub control: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WindowsReceiptTest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line_patterns: Vec<String>,
}

pub fn validate_windows_policy(suite: &Suite, policy: &WindowsPolicy) -> Result<(), String> {
    if !suite.platforms.iter().any(|p| p == "windows") {
        return Err(format!(
            "suite {}: windows policy declared but platforms does not include windows",
            suite.id
        ));
    }

    if let Some(opt_in) = &policy.opt_in {
        let control_regex = Regex::new(r"^[A-Z][A-Z0-9_]+$").map_err(|e| e.to_string())?;
        if !control_regex.is_match(&opt_in.control) {
            return Err(format!(
                "suite {}: invalid opt-in control variable name {:?}",
                suite.id, opt_in.control
            ));
        }
        for req in &opt_in.requires {
            if !KNOWN_REQUIRES.contains(&req.as_str()) {
                return Err(format!("suite {}: unknown opt-in require {req}", suite.id));
            }
        }
    }

    for pattern in &policy.marker_patterns {
        Regex::new(pattern).map_err(|err| {
            format!(
                "suite {}: invalid marker regex pattern {:?}: {err}",
                suite.id, pattern
            )
        })?;
    }

    match policy.satisfaction.as_str() {
        "cargo" => {
            if policy.body {
                return Err(format!(
                    "suite {}: cargo satisfaction cannot specify body = true",
                    suite.id
                ));
            }
            if !policy.tests.is_empty() {
                return Err(format!(
                    "suite {}: cargo satisfaction cannot specify tests",
                    suite.id
                ));
            }
            if !policy.unlaunched.is_empty() {
                return Err(format!(
                    "suite {}: cargo satisfaction cannot specify unlaunched",
                    suite.id
                ));
            }
        }
        "receipts" => {
            if policy.tests.is_empty() {
                return Err(format!(
                    "suite {}: receipts satisfaction requires non-empty tests",
                    suite.id
                ));
            }
            let mut seen = BTreeSet::new();
            for test in &policy.tests {
                if !seen.insert(test.name.clone()) {
                    return Err(format!(
                        "suite {}: duplicate receipt test name {}",
                        suite.id, test.name
                    ));
                }
                for pattern in &test.line_patterns {
                    Regex::new(pattern).map_err(|err| {
                        format!(
                            "suite {} test {}: invalid line regex pattern {:?}: {err}",
                            suite.id, test.name, pattern
                        )
                    })?;
                }
            }
            for unl in &policy.unlaunched {
                if seen.contains(unl) {
                    return Err(format!(
                        "suite {}: receipt test {unl} is also declared unlaunched",
                        suite.id
                    ));
                }
            }
        }
        "ordinary-owner" => {
            if !policy.tests.is_empty()
                || !policy.markers.is_empty()
                || !policy.marker_patterns.is_empty()
                || !policy.args.is_empty()
                || policy.acknowledgement.is_some()
                || policy.opt_in.is_some()
                || !policy.unlaunched.is_empty()
                || policy.body
            {
                return Err(format!(
                    "suite {}: ordinary-owner satisfaction cannot specify extra policy fields",
                    suite.id
                ));
            }
        }
        other => {
            return Err(format!("suite {}: unknown satisfaction {other}", suite.id));
        }
    }

    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WindowsDisposition {
    Passed,
    OptedOut,
    Blocked,
    Failed,
    TimedOut,
    Unexecuted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanStatus {
    Ready,
    OptedOut,
    Blocked(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsPlannedCommand {
    pub is_receipt: bool,
    pub test_name: Option<String>,
    pub argv: Vec<String>,
    pub expected_markers: Vec<String>,
    pub expected_marker_patterns: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsPlanItem {
    pub id: String,
    pub package: String,
    pub target: String,
    pub required_features: Vec<String>,
    pub timeout_seconds: u64,
    pub serial_group: Option<String>,
    /// Intra-binary test thread count for Windows package suites (`None` for
    /// integration suites, which ignore this field on Windows).
    pub test_threads: Option<u8>,
    pub default_full: bool,
    pub status: PlanStatus,
    pub commands: Vec<WindowsPlannedCommand>,
    pub policy: Option<WindowsPolicy>,
}

/// Effective positive test-thread count derived from an optional registry setting.
pub fn effective_test_threads(test_threads: Option<u8>) -> u8 {
    test_threads.unwrap_or(1).max(1)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsPlan {
    pub items: Vec<WindowsPlanItem>,
}

const INSTALLED_PAYLOAD_PACKAGE: &str = "solstone-core-installed-payload";
const TEST_FIXTURE_PIN_FEATURE: &str = "test-fixture-pin";
const SENSITIVE_INTEGRATION_FEATURES: &[&str] = &["test-hooks", TEST_FIXTURE_PIN_FEATURE];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceDepEdge {
    pub package: String,
    pub dep_key: String,
    pub uses_default_features: bool,
    pub features: Vec<String>,
    pub optional: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspacePackageMetadata {
    pub name: String,
    pub manifest_dir: PathBuf,
    pub features: BTreeMap<String, Vec<String>>,
    pub normal_and_build_deps: Vec<WorkspaceDepEdge>,
    pub dev_deps: Vec<WorkspaceDepEdge>,
    pub test_targets: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceMetadata {
    pub id_to_name: BTreeMap<String, String>,
    pub packages: BTreeMap<String, WorkspacePackageMetadata>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceFeatureClosure {
    pub packages: BTreeSet<String>,
    pub features: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsPackageBatch {
    pub packages: Vec<String>,
    pub package_features: BTreeMap<String, Vec<String>>,
    pub timeout_seconds: u64,
    pub forbids_installed_payload_fixture_pin: bool,
}

impl WindowsPackageBatch {
    pub fn feature_specs(&self) -> Vec<String> {
        let mut specs = Vec::new();
        for package in &self.packages {
            if let Some(features) = self.package_features.get(package) {
                for feature in features {
                    specs.push(format!("{package}/{feature}"));
                }
            }
        }
        specs
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsIntegrationBatch {
    pub suite_ids: Vec<String>,
    pub packages: Vec<String>,
    pub targets: Vec<String>,
    pub suite_targets: Vec<(String, String)>,
    pub suite_features: BTreeMap<(String, String), Vec<String>>,
    pub timeout_seconds: u64,
    pub forbids_installed_payload_fixture_pin: bool,
}

impl WindowsIntegrationBatch {
    pub fn feature_specs(&self) -> Vec<String> {
        let mut specs = BTreeSet::new();
        for ((package, _), features) in &self.suite_features {
            for feature in features {
                specs.insert(format!("{package}/{feature}"));
            }
        }
        specs.into_iter().collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackageBatchArtifacts {
    pub executables: BTreeMap<String, PathBuf>,
    pub member_errors: BTreeMap<String, String>,
    pub rejected_executables: BTreeSet<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntegrationBatchArtifacts {
    pub executables: BTreeMap<(String, String), PathBuf>,
    pub member_errors: BTreeMap<(String, String), String>,
    pub rejected_executables: BTreeSet<PathBuf>,
}

pub fn is_package_suite(item: &WindowsPlanItem) -> bool {
    item.id.starts_with("package::") && item.target == "lib" && item.policy.is_none()
}

pub fn is_ordinary_owner_suite(item: &WindowsPlanItem) -> bool {
    item.policy
        .as_ref()
        .is_some_and(|policy| policy.satisfaction == "ordinary-owner")
}

pub fn is_integration_suite(item: &WindowsPlanItem) -> bool {
    !is_package_suite(item) && !is_ordinary_owner_suite(item)
}

fn split_top_level_cfg_args(input: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut in_quotes = false;
    let mut escaped = false;
    let mut start = 0usize;
    for (idx, ch) in input.char_indices() {
        if in_quotes {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_quotes = false;
            }
            continue;
        }
        match ch {
            '"' => in_quotes = true,
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(input[start..idx].trim());
                start = idx + 1;
            }
            _ => {}
        }
    }
    let tail = input[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

fn eval_windows_cfg_expr(expr: &str) -> Option<bool> {
    let expr = expr.trim();
    if let Some(inner) = expr.strip_prefix("all(").and_then(|s| s.strip_suffix(')')) {
        let mut all_known_true = true;
        for part in split_top_level_cfg_args(inner) {
            match eval_windows_cfg_expr(part) {
                Some(false) => return Some(false),
                Some(true) => {}
                None => all_known_true = false,
            }
        }
        return if all_known_true { Some(true) } else { None };
    }
    if let Some(inner) = expr.strip_prefix("any(").and_then(|s| s.strip_suffix(')')) {
        let mut all_known_false = true;
        for part in split_top_level_cfg_args(inner) {
            match eval_windows_cfg_expr(part) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => all_known_false = false,
            }
        }
        return if all_known_false { Some(false) } else { None };
    }
    if let Some(inner) = expr.strip_prefix("not(").and_then(|s| s.strip_suffix(')')) {
        return eval_windows_cfg_expr(inner).map(|v| !v);
    }
    match expr {
        "windows" => return Some(true),
        "unix" => return Some(false),
        _ => {}
    }
    if let Some((key, raw_val)) = expr.split_once('=') {
        let key = key.trim();
        let val = raw_val.trim().strip_prefix('"')?.strip_suffix('"')?;
        return match key {
            "target_os" => Some(val == "windows"),
            "target_family" => Some(val == "windows"),
            "target_arch" => Some(val == "x86_64"),
            "target_env" => Some(val == "msvc"),
            "target_vendor" => Some(val == "pc"),
            "target_pointer_width" => Some(val == "64"),
            "target_endian" => Some(val == "little"),
            _ => None,
        };
    }
    None
}

pub fn eval_windows_cfg_target(target: Option<&str>) -> bool {
    let Some(raw) = target.map(str::trim).filter(|s| !s.is_empty()) else {
        return true;
    };
    if let Some(inner) = raw.strip_prefix("cfg(").and_then(|s| s.strip_suffix(')')) {
        eval_windows_cfg_expr(inner).unwrap_or(true)
    } else {
        raw == "x86_64-pc-windows-msvc"
    }
}

pub fn parse_workspace_metadata(output: &str) -> Result<WorkspaceMetadata, String> {
    #[derive(Deserialize)]
    struct RawDep {
        name: String,
        #[serde(default)]
        rename: Option<String>,
        #[serde(default)]
        kind: Option<String>,
        #[serde(default)]
        target: Option<String>,
        #[serde(default)]
        uses_default_features: bool,
        #[serde(default)]
        features: Vec<String>,
        #[serde(default)]
        optional: bool,
    }
    #[derive(Deserialize)]
    struct RawTarget {
        name: String,
        #[serde(default)]
        kind: Vec<String>,
    }
    #[derive(Deserialize)]
    struct RawPackage {
        id: String,
        name: String,
        #[serde(default)]
        manifest_path: String,
        #[serde(default)]
        features: BTreeMap<String, Vec<String>>,
        #[serde(default)]
        dependencies: Vec<RawDep>,
        #[serde(default)]
        targets: Vec<RawTarget>,
    }
    #[derive(Deserialize)]
    struct RawMetadata {
        packages: Vec<RawPackage>,
    }

    let raw: RawMetadata = serde_json::from_str(output)
        .map_err(|error| format!("invalid Cargo package metadata: {error}"))?;
    if raw.packages.is_empty() {
        return Err("Cargo metadata contains no packages".to_owned());
    }
    let mut meta = WorkspaceMetadata::default();
    for pkg in raw.packages {
        if meta.id_to_name.insert(pkg.id, pkg.name.clone()).is_some() {
            return Err("duplicate Cargo package identity".to_owned());
        }
        let manifest_dir = if pkg.manifest_path.is_empty() {
            PathBuf::new()
        } else {
            Path::new(&pkg.manifest_path)
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default()
        };
        let mut normal_and_build_deps = Vec::new();
        let mut dev_deps = Vec::new();
        for dep in pkg.dependencies {
            if !eval_windows_cfg_target(dep.target.as_deref()) {
                continue;
            }
            let dep_key = dep.rename.unwrap_or_else(|| dep.name.clone());
            let edge = WorkspaceDepEdge {
                package: dep.name,
                dep_key,
                uses_default_features: dep.uses_default_features,
                features: dep.features,
                optional: dep.optional,
            };
            match dep.kind.as_deref() {
                Some("dev") => dev_deps.push(edge),
                _ => normal_and_build_deps.push(edge),
            }
        }
        let test_targets = pkg
            .targets
            .into_iter()
            .filter(|t| t.kind.iter().any(|k| k == "test"))
            .map(|t| t.name)
            .collect();
        meta.packages.insert(
            pkg.name.clone(),
            WorkspacePackageMetadata {
                name: pkg.name,
                manifest_dir,
                features: pkg.features,
                normal_and_build_deps,
                dev_deps,
                test_targets,
            },
        );
    }
    Ok(meta)
}

pub fn windows_feature_closure(
    meta: &WorkspaceMetadata,
    root_package: &str,
    required_features: &[String],
) -> WorkspaceFeatureClosure {
    let mut closure = WorkspaceFeatureClosure::default();
    let mut active_dep_keys: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut weak_dep_features: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    let mut pending_packages: Vec<String> = Vec::new();
    let mut pending_features: Vec<(String, String)> = Vec::new();

    let enqueue_package =
        |pkg: &str, closure: &mut WorkspaceFeatureClosure, pending_packages: &mut Vec<String>| {
            if closure.packages.insert(pkg.to_owned()) {
                pending_packages.push(pkg.to_owned());
            }
        };
    let enqueue_feature = |pkg: &str,
                           feat: &str,
                           closure: &mut WorkspaceFeatureClosure,
                           pending_features: &mut Vec<(String, String)>| {
        if closure
            .features
            .entry(pkg.to_owned())
            .or_default()
            .insert(feat.to_owned())
        {
            pending_features.push((pkg.to_owned(), feat.to_owned()));
        }
    };

    enqueue_package(root_package, &mut closure, &mut pending_packages);
    if let Some(root_meta) = meta.packages.get(root_package)
        && root_meta.features.contains_key("default")
    {
        enqueue_feature(root_package, "default", &mut closure, &mut pending_features);
    }
    for feat in required_features {
        enqueue_feature(root_package, feat, &mut closure, &mut pending_features);
    }

    let activate_edge = |owner: &str,
                         edge: &WorkspaceDepEdge,
                         meta: &WorkspaceMetadata,
                         closure: &mut WorkspaceFeatureClosure,
                         active_dep_keys: &mut BTreeMap<String, BTreeSet<String>>,
                         weak_dep_features: &BTreeMap<(String, String), BTreeSet<String>>,
                         pending_packages: &mut Vec<String>,
                         pending_features: &mut Vec<(String, String)>| {
        active_dep_keys
            .entry(owner.to_owned())
            .or_default()
            .insert(edge.dep_key.clone());
        if let Some(dep_meta) = meta.packages.get(&edge.package) {
            enqueue_package(&edge.package, closure, pending_packages);
            if edge.uses_default_features && dep_meta.features.contains_key("default") {
                enqueue_feature(&edge.package, "default", closure, pending_features);
            }
            for df in &edge.features {
                enqueue_feature(&edge.package, df, closure, pending_features);
            }
            if let Some(weaks) = weak_dep_features.get(&(owner.to_owned(), edge.dep_key.clone())) {
                for wf in weaks {
                    enqueue_feature(&edge.package, wf, closure, pending_features);
                }
            }
        }
    };

    while !pending_packages.is_empty() || !pending_features.is_empty() {
        while let Some(pkg_name) = pending_packages.pop() {
            let Some(pkg_meta) = meta.packages.get(&pkg_name) else {
                continue;
            };
            let include_dev = pkg_name == root_package;
            let edges = pkg_meta.normal_and_build_deps.iter().chain(if include_dev {
                pkg_meta.dev_deps.as_slice()
            } else {
                &[]
            });
            for edge in edges {
                if !edge.optional {
                    activate_edge(
                        &pkg_name,
                        edge,
                        meta,
                        &mut closure,
                        &mut active_dep_keys,
                        &weak_dep_features,
                        &mut pending_packages,
                        &mut pending_features,
                    );
                }
            }
        }

        while let Some((pkg_name, feat_name)) = pending_features.pop() {
            let Some(pkg_meta) = meta.packages.get(&pkg_name) else {
                continue;
            };
            let include_dev = pkg_name == root_package;
            let Some(rules) = pkg_meta.features.get(&feat_name) else {
                continue;
            };
            for rule in rules {
                if let Some(dep_key) = rule.strip_prefix("dep:") {
                    let edges = pkg_meta.normal_and_build_deps.iter().chain(if include_dev {
                        pkg_meta.dev_deps.as_slice()
                    } else {
                        &[]
                    });
                    for edge in edges.filter(|e| e.dep_key == dep_key) {
                        activate_edge(
                            &pkg_name,
                            edge,
                            meta,
                            &mut closure,
                            &mut active_dep_keys,
                            &weak_dep_features,
                            &mut pending_packages,
                            &mut pending_features,
                        );
                    }
                } else if let Some((dep_key, subfeat)) = rule.split_once("?/") {
                    weak_dep_features
                        .entry((pkg_name.clone(), dep_key.to_owned()))
                        .or_default()
                        .insert(subfeat.to_owned());
                    if active_dep_keys
                        .get(&pkg_name)
                        .is_some_and(|keys| keys.contains(dep_key))
                    {
                        let edges = pkg_meta.normal_and_build_deps.iter().chain(if include_dev {
                            pkg_meta.dev_deps.as_slice()
                        } else {
                            &[]
                        });
                        for edge in edges.filter(|e| e.dep_key == dep_key) {
                            if meta.packages.contains_key(&edge.package) {
                                enqueue_feature(
                                    &edge.package,
                                    subfeat,
                                    &mut closure,
                                    &mut pending_features,
                                );
                            }
                        }
                    }
                } else if let Some((dep_key, subfeat)) = rule.split_once('/') {
                    let edges = pkg_meta.normal_and_build_deps.iter().chain(if include_dev {
                        pkg_meta.dev_deps.as_slice()
                    } else {
                        &[]
                    });
                    for edge in edges.filter(|e| e.dep_key == dep_key) {
                        activate_edge(
                            &pkg_name,
                            edge,
                            meta,
                            &mut closure,
                            &mut active_dep_keys,
                            &weak_dep_features,
                            &mut pending_packages,
                            &mut pending_features,
                        );
                        if meta.packages.contains_key(&edge.package) {
                            enqueue_feature(
                                &edge.package,
                                subfeat,
                                &mut closure,
                                &mut pending_features,
                            );
                        }
                    }
                } else {
                    if pkg_meta.features.contains_key(rule) {
                        enqueue_feature(&pkg_name, rule, &mut closure, &mut pending_features);
                    }
                    let edges = pkg_meta.normal_and_build_deps.iter().chain(if include_dev {
                        pkg_meta.dev_deps.as_slice()
                    } else {
                        &[]
                    });
                    for edge in edges.filter(|e| e.optional && e.dep_key == *rule) {
                        activate_edge(
                            &pkg_name,
                            edge,
                            meta,
                            &mut closure,
                            &mut active_dep_keys,
                            &weak_dep_features,
                            &mut pending_packages,
                            &mut pending_features,
                        );
                    }
                }
            }
        }
    }

    closure
}

fn activates_installed_payload_pin(closure: &WorkspaceFeatureClosure) -> bool {
    closure
        .features
        .get(INSTALLED_PAYLOAD_PACKAGE)
        .is_some_and(|feats| feats.contains(TEST_FIXTURE_PIN_FEATURE))
}

fn depends_on_installed_payload_without_pin(closure: &WorkspaceFeatureClosure) -> bool {
    closure.packages.contains(INSTALLED_PAYLOAD_PACKAGE)
        && !activates_installed_payload_pin(closure)
}

fn installed_payload_pin_conflict(
    a: &WorkspaceFeatureClosure,
    b: &WorkspaceFeatureClosure,
) -> bool {
    (activates_installed_payload_pin(a) && depends_on_installed_payload_without_pin(b))
        || (activates_installed_payload_pin(b) && depends_on_installed_payload_without_pin(a))
}

fn sorted_features(features: &[String]) -> Vec<String> {
    let mut copy = features.to_vec();
    copy.sort();
    copy.dedup();
    copy
}

pub fn windows_package_batches(
    plan: &WindowsPlan,
    meta: &WorkspaceMetadata,
) -> Vec<WindowsPackageBatch> {
    struct ReadyPkg<'a> {
        item: &'a WindowsPlanItem,
        closure: WorkspaceFeatureClosure,
    }
    let ready: Vec<ReadyPkg<'_>> = plan
        .items
        .iter()
        .filter(|item| is_package_suite(item) && item.status == PlanStatus::Ready)
        .map(|item| ReadyPkg {
            item,
            closure: windows_feature_closure(meta, &item.package, &item.required_features),
        })
        .collect();

    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (idx, candidate) in ready.iter().enumerate() {
        let mut placed = false;
        for group in &mut groups {
            let conflicts = group.iter().any(|&other_idx| {
                let other = &ready[other_idx];
                candidate.item.required_features.is_empty()
                    != other.item.required_features.is_empty()
                    || candidate.item.package == other.item.package
                    || installed_payload_pin_conflict(&candidate.closure, &other.closure)
            });
            if !conflicts {
                group.push(idx);
                placed = true;
                break;
            }
        }
        if !placed {
            groups.push(vec![idx]);
        }
    }

    groups
        .into_iter()
        .map(|indices| {
            let mut packages = Vec::with_capacity(indices.len());
            let mut package_features = BTreeMap::new();
            let mut timeout_seconds = 0u64;
            let mut any_activates_pin = false;
            let mut any_depends_without_pin = false;
            for idx in indices {
                let entry = &ready[idx];
                packages.push(entry.item.package.clone());
                package_features.insert(
                    entry.item.package.clone(),
                    entry.item.required_features.clone(),
                );
                timeout_seconds += entry.item.timeout_seconds;
                any_activates_pin |= activates_installed_payload_pin(&entry.closure);
                any_depends_without_pin |= depends_on_installed_payload_without_pin(&entry.closure);
            }
            WindowsPackageBatch {
                packages,
                package_features,
                timeout_seconds,
                forbids_installed_payload_fixture_pin: !any_activates_pin
                    || any_depends_without_pin,
            }
        })
        .collect()
}

pub fn windows_integration_batches(
    plan: &WindowsPlan,
    meta: &WorkspaceMetadata,
) -> Vec<WindowsIntegrationBatch> {
    struct ReadySuite<'a> {
        item: &'a WindowsPlanItem,
        sorted_req: Vec<String>,
        closure: WorkspaceFeatureClosure,
    }
    let ready: Vec<ReadySuite<'_>> = plan
        .items
        .iter()
        .filter(|item| is_integration_suite(item) && item.status == PlanStatus::Ready)
        .map(|item| ReadySuite {
            item,
            sorted_req: sorted_features(&item.required_features),
            closure: windows_feature_closure(meta, &item.package, &item.required_features),
        })
        .collect();

    let empty_set = BTreeSet::new();
    let activates_extra_feature_on =
        |src: &WorkspaceFeatureClosure, dst: &ReadySuite<'_>| -> bool {
            let Some(src_feats) = src.features.get(&dst.item.package) else {
                return false;
            };
            let dst_feats = dst
                .closure
                .features
                .get(&dst.item.package)
                .unwrap_or(&empty_set);
            src_feats.iter().any(|feat| !dst_feats.contains(feat))
        };

    let target_name_collides = |a: &WindowsPlanItem, b: &WindowsPlanItem| -> bool {
        if a.package == b.package {
            return false;
        }
        let b_has_a = meta
            .packages
            .get(&b.package)
            .is_some_and(|p| p.test_targets.contains(&a.target));
        let a_has_b = meta
            .packages
            .get(&a.package)
            .is_some_and(|p| p.test_targets.contains(&b.target));
        b_has_a || a_has_b
    };

    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (idx, candidate) in ready.iter().enumerate() {
        let mut placed = false;
        for group in &mut groups {
            let conflicts = group.iter().any(|&other_idx| {
                let other = &ready[other_idx];
                candidate.item.required_features.is_empty()
                    != other.item.required_features.is_empty()
                    || (candidate.item.package == other.item.package
                        && candidate.sorted_req != other.sorted_req)
                    || activates_extra_feature_on(&candidate.closure, other)
                    || activates_extra_feature_on(&other.closure, candidate)
                    || installed_payload_pin_conflict(&candidate.closure, &other.closure)
                    || target_name_collides(candidate.item, other.item)
            });
            if !conflicts {
                group.push(idx);
                placed = true;
                break;
            }
        }
        if !placed {
            groups.push(vec![idx]);
        }
    }

    groups
        .into_iter()
        .map(|indices| {
            let mut suite_ids = Vec::with_capacity(indices.len());
            let mut packages_seen = BTreeSet::new();
            let mut packages = Vec::new();
            let mut targets_seen = BTreeSet::new();
            let mut targets = Vec::new();
            let mut suite_targets = Vec::with_capacity(indices.len());
            let mut suite_features = BTreeMap::new();
            let mut timeout_seconds = 0u64;
            let mut any_activates_pin = false;
            let mut any_depends_without_pin = false;
            for idx in indices {
                let entry = &ready[idx];
                suite_ids.push(entry.item.id.clone());
                if packages_seen.insert(entry.item.package.clone()) {
                    packages.push(entry.item.package.clone());
                }
                if targets_seen.insert(entry.item.target.clone()) {
                    targets.push(entry.item.target.clone());
                }
                let key = (entry.item.package.clone(), entry.item.target.clone());
                suite_targets.push(key.clone());
                suite_features.insert(key, entry.item.required_features.clone());
                timeout_seconds += entry.item.timeout_seconds;
                any_activates_pin |= activates_installed_payload_pin(&entry.closure);
                any_depends_without_pin |= depends_on_installed_payload_without_pin(&entry.closure);
            }
            WindowsIntegrationBatch {
                suite_ids,
                packages,
                targets,
                suite_targets,
                suite_features,
                timeout_seconds,
                forbids_installed_payload_fixture_pin: !any_activates_pin
                    || any_depends_without_pin,
            }
        })
        .collect()
}

pub fn cargo_package_names(output: &str) -> Result<BTreeMap<String, String>, String> {
    Ok(parse_workspace_metadata(output)?.id_to_name)
}

pub fn package_test_artifacts(
    output: &str,
    names: &BTreeMap<String, String>,
    batch: &WindowsPackageBatch,
) -> Result<PackageBatchArtifacts, String> {
    let mut result = PackageBatchArtifacts::default();
    let mut finished = false;
    let harness_start = Regex::new(r"^running \d+ tests?$").unwrap();
    for line in output.lines() {
        // Cargo's JSON protocol ends before the first library harness starts.
        // Test failure bodies can themselves contain arbitrary, multi-line JSON.
        if harness_start.is_match(line) {
            if !finished {
                return Err("library harness started before Cargo finished".to_owned());
            }
            break;
        }
        if !line.trim_start().starts_with('{') {
            continue;
        }
        let value: serde_json::Value = serde_json::from_str(line)
            .map_err(|error| format!("invalid Cargo artifact message: {error}"))?;
        if value["reason"] == "build-finished" {
            if finished || value["success"] != true {
                return Err("Cargo batch did not finish successfully exactly once".to_owned());
            }
            finished = true;
            continue;
        }
        if value["reason"] != "compiler-artifact" {
            continue;
        }
        if batch.forbids_installed_payload_fixture_pin
            && let Some(id) = value["package_id"].as_str()
            && names
                .get(id)
                .is_some_and(|name| name == INSTALLED_PAYLOAD_PACKAGE)
            && value["features"]
                .as_array()
                .is_some_and(|feats| feats.iter().any(|f| f == TEST_FIXTURE_PIN_FEATURE))
        {
            return Err(format!(
                "package {INSTALLED_PAYLOAD_PACKAGE}: unexpected {TEST_FIXTURE_PIN_FEATURE} feature in non-pin batch"
            ));
        }
        if value["profile"]["test"] != true
            || !value["target"]["kind"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "lib"))
        {
            continue;
        }
        let id = value["package_id"]
            .as_str()
            .ok_or("test artifact lacks package_id")?;
        let name = names
            .get(id)
            .ok_or_else(|| format!("unknown Cargo package identity {id}"))?;
        if !batch.packages.contains(name) {
            continue;
        }
        let executable = value["executable"]
            .as_str()
            .filter(|path| !path.is_empty())
            .ok_or_else(|| format!("package {name}: missing test executable"))?;
        let features = value["features"]
            .as_array()
            .ok_or_else(|| format!("package {name}: missing artifact features"))?;
        if result.executables.contains_key(name) || result.member_errors.contains_key(name) {
            return Err(format!("package {name}: duplicate test executable"));
        }
        let declared = batch
            .package_features
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if !declared
            .iter()
            .all(|feature| features.iter().any(|actual| actual == feature))
        {
            result.member_errors.insert(
                name.clone(),
                format!("package {name}: artifact lacks declared features"),
            );
            result
                .rejected_executables
                .insert(PathBuf::from(executable));
            continue;
        }
        result
            .executables
            .insert(name.clone(), PathBuf::from(executable));
    }
    if !finished {
        return Err("Cargo batch output lacks build-finished".to_owned());
    }
    Ok(result)
}

pub fn integration_test_artifacts(
    output: &str,
    names: &BTreeMap<String, String>,
    batch: &WindowsIntegrationBatch,
) -> Result<IntegrationBatchArtifacts, String> {
    let mut result = IntegrationBatchArtifacts::default();
    let mut finished = false;
    let harness_start = Regex::new(r"^running \d+ tests?$").unwrap();
    for line in output.lines() {
        if harness_start.is_match(line) {
            if !finished {
                return Err("integration harness started before Cargo finished".to_owned());
            }
            break;
        }
        if !line.trim_start().starts_with('{') {
            continue;
        }
        let value: serde_json::Value = serde_json::from_str(line)
            .map_err(|error| format!("invalid Cargo artifact message: {error}"))?;
        if value["reason"] == "build-finished" {
            if finished || value["success"] != true {
                return Err(
                    "Cargo integration batch did not finish successfully exactly once".to_owned(),
                );
            }
            finished = true;
            continue;
        }
        if value["reason"] != "compiler-artifact" {
            continue;
        }
        if batch.forbids_installed_payload_fixture_pin
            && let Some(id) = value["package_id"].as_str()
            && names
                .get(id)
                .is_some_and(|name| name == INSTALLED_PAYLOAD_PACKAGE)
            && value["features"]
                .as_array()
                .is_some_and(|feats| feats.iter().any(|f| f == TEST_FIXTURE_PIN_FEATURE))
        {
            return Err(format!(
                "package {INSTALLED_PAYLOAD_PACKAGE}: unexpected {TEST_FIXTURE_PIN_FEATURE} feature in non-pin integration batch"
            ));
        }
        if value["profile"]["test"] != true
            || !value["target"]["kind"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "test"))
        {
            continue;
        }
        let id = value["package_id"]
            .as_str()
            .ok_or("integration test artifact lacks package_id")?;
        let name = names
            .get(id)
            .ok_or_else(|| format!("unknown Cargo package identity {id}"))?;
        let target_name = value["target"]["name"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("package {name}: integration artifact lacks target name"))?;
        let key = (name.clone(), target_name.to_owned());
        let Some(declared) = batch.suite_features.get(&key) else {
            return Err(format!(
                "unexpected integration test artifact {name}::{target_name}"
            ));
        };
        let executable = value["executable"]
            .as_str()
            .filter(|path| !path.is_empty())
            .ok_or_else(|| format!("suite {name}::{target_name}: missing test executable"))?;
        let features = value["features"]
            .as_array()
            .ok_or_else(|| format!("suite {name}::{target_name}: missing artifact features"))?;
        if result.executables.contains_key(&key) || result.member_errors.contains_key(&key) {
            return Err(format!(
                "suite {name}::{target_name}: duplicate test executable"
            ));
        }
        if !declared
            .iter()
            .all(|feature| features.iter().any(|actual| actual == feature))
        {
            result.member_errors.insert(
                key,
                format!("suite {name}::{target_name}: artifact lacks declared features"),
            );
            result
                .rejected_executables
                .insert(PathBuf::from(executable));
            continue;
        }
        if let Some(unexpected) = SENSITIVE_INTEGRATION_FEATURES.iter().find(|&&sens| {
            features.iter().any(|actual| actual == sens) && !declared.iter().any(|req| req == sens)
        }) {
            result.member_errors.insert(
                key,
                format!(
                    "suite {name}::{target_name}: artifact activated unexpected sensitive feature {unexpected}"
                ),
            );
            result
                .rejected_executables
                .insert(PathBuf::from(executable));
            continue;
        }
        result.executables.insert(key, PathBuf::from(executable));
    }
    if !finished {
        return Err("Cargo integration batch output lacks build-finished".to_owned());
    }
    Ok(result)
}

#[derive(Debug, PartialEq, Eq)]
pub struct PackageTestResult {
    pub executed: usize,
    pub passed: bool,
}

pub fn plan_windows(
    registry: &Registry,
    controls: &BTreeMap<String, bool>,
    probes: &BTreeMap<String, bool>,
) -> Result<WindowsPlan, String> {
    let mut items = Vec::new();

    for suite in &registry.suites {
        if !suite.platforms.iter().any(|p| p == "windows") {
            continue;
        }

        let timeout_seconds = registry
            .timeouts
            .get(&suite.timeout)
            .copied()
            .ok_or_else(|| {
                format!(
                    "suite {}: timeout class {:?} not found in registry",
                    suite.id, suite.timeout
                )
            })?;

        let status = if let Some(policy) = &suite.windows {
            if let Some(opt_in) = &policy.opt_in {
                let enabled = controls.get(&opt_in.control).copied().unwrap_or(false);
                if !enabled {
                    PlanStatus::OptedOut
                } else {
                    let mut missing = Vec::new();
                    for req in &opt_in.requires {
                        let present = probes.get(req).copied().unwrap_or(false);
                        if !present {
                            missing.push(req.clone());
                        }
                    }
                    if missing.is_empty() {
                        PlanStatus::Ready
                    } else {
                        PlanStatus::Blocked(missing.join(", "))
                    }
                }
            } else {
                PlanStatus::Ready
            }
        } else {
            PlanStatus::Ready
        };

        let mut commands = Vec::new();
        if status == PlanStatus::Ready {
            if let Some(policy) = &suite.windows {
                match policy.satisfaction.as_str() {
                    "ordinary-owner" => {
                        let mut argv = vec![
                            "cargo".to_owned(),
                            "test".to_owned(),
                            "--manifest-path".to_owned(),
                            r"core\Cargo.toml".to_owned(),
                            "--locked".to_owned(),
                            "-p".to_owned(),
                            suite.package.clone(),
                            "--test".to_owned(),
                            suite.target.clone(),
                        ];
                        if !suite.required_features.is_empty() {
                            argv.push("--features".to_owned());
                            argv.push(suite.required_features.join(","));
                        }
                        argv.push("--".to_owned());
                        argv.push("--nocapture".to_owned());
                        commands.push(WindowsPlannedCommand {
                            is_receipt: false,
                            test_name: None,
                            argv,
                            expected_markers: vec![],
                            expected_marker_patterns: vec![],
                        });
                    }
                    "receipts" => {
                        if policy.body {
                            let mut argv = vec![
                                "cargo".to_owned(),
                                "test".to_owned(),
                                "--manifest-path".to_owned(),
                                "core/Cargo.toml".to_owned(),
                                "--locked".to_owned(),
                                "-p".to_owned(),
                                suite.package.clone(),
                                "--test".to_owned(),
                                suite.target.clone(),
                            ];
                            if !suite.required_features.is_empty() {
                                argv.push("--features".to_owned());
                                argv.push(suite.required_features.join(","));
                            }
                            argv.push("--".to_owned());
                            argv.push("--nocapture".to_owned());
                            argv.extend(policy.args.clone());

                            commands.push(WindowsPlannedCommand {
                                is_receipt: false,
                                test_name: None,
                                argv,
                                expected_markers: policy.markers.clone(),
                                expected_marker_patterns: policy.marker_patterns.clone(),
                            });
                        }
                        for test in &policy.tests {
                            let mut argv = vec![
                                "cargo".to_owned(),
                                "test".to_owned(),
                                "--manifest-path".to_owned(),
                                "core/Cargo.toml".to_owned(),
                                "--locked".to_owned(),
                                "-p".to_owned(),
                                suite.package.clone(),
                                "--test".to_owned(),
                                suite.target.clone(),
                            ];
                            if !suite.required_features.is_empty() {
                                argv.push("--features".to_owned());
                                argv.push(suite.required_features.join(","));
                            }
                            argv.push("--".to_owned());
                            argv.push("--ignored".to_owned());
                            argv.push("--exact".to_owned());
                            argv.push(test.name.clone());
                            argv.push("--show-output".to_owned());

                            commands.push(WindowsPlannedCommand {
                                is_receipt: true,
                                test_name: Some(test.name.clone()),
                                argv,
                                expected_markers: test.lines.clone(),
                                expected_marker_patterns: test.line_patterns.clone(),
                            });
                        }
                    }
                    "cargo" => {
                        let mut argv = vec![
                            "cargo".to_owned(),
                            "test".to_owned(),
                            "--manifest-path".to_owned(),
                            "core/Cargo.toml".to_owned(),
                            "--locked".to_owned(),
                            "-p".to_owned(),
                            suite.package.clone(),
                            "--test".to_owned(),
                            suite.target.clone(),
                        ];
                        if !suite.required_features.is_empty() {
                            argv.push("--features".to_owned());
                            argv.push(suite.required_features.join(","));
                        }
                        argv.push("--".to_owned());
                        argv.push("--nocapture".to_owned());
                        argv.extend(policy.args.clone());

                        commands.push(WindowsPlannedCommand {
                            is_receipt: false,
                            test_name: None,
                            argv,
                            expected_markers: policy.markers.clone(),
                            expected_marker_patterns: policy.marker_patterns.clone(),
                        });
                    }
                    _ => {}
                }
            } else {
                let mut argv = vec![
                    "cargo".to_owned(),
                    "test".to_owned(),
                    "--manifest-path".to_owned(),
                    "core/Cargo.toml".to_owned(),
                    "--locked".to_owned(),
                    "-p".to_owned(),
                    suite.package.clone(),
                    "--test".to_owned(),
                    suite.target.clone(),
                ];
                if !suite.required_features.is_empty() {
                    argv.push("--features".to_owned());
                    argv.push(suite.required_features.join(","));
                }
                argv.push("--".to_owned());
                argv.push("--nocapture".to_owned());

                commands.push(WindowsPlannedCommand {
                    is_receipt: false,
                    test_name: None,
                    argv,
                    expected_markers: vec![],
                    expected_marker_patterns: vec![],
                });
            }
        }

        items.push(WindowsPlanItem {
            id: suite.id.clone(),
            package: suite.package.clone(),
            target: suite.target.clone(),
            required_features: suite.required_features.clone(),
            timeout_seconds,
            serial_group: suite.serial_group.clone(),
            test_threads: None,
            default_full: suite.default_full,
            status,
            commands,
            policy: suite.windows.clone(),
        });
    }

    // A package suite that lists windows runs its library tests here, with the
    // features and declared `test_threads` (defaulting to one) its Linux and
    // macOS run uses. Binary targets stay out: the evidence row counts the last
    // result line, which a binary with no tests would report as zero.
    for package_suite in &registry.package_suites {
        if !package_suite.platforms.iter().any(|p| p == "windows") {
            continue;
        }
        let timeout_seconds = registry
            .timeouts
            .get(&package_suite.timeout)
            .copied()
            .ok_or_else(|| {
                format!(
                    "suite {}: timeout class {:?} not found in registry",
                    package_suite.id, package_suite.timeout
                )
            })?;
        let threads = effective_test_threads(package_suite.test_threads);
        let mut argv = vec![
            "cargo".to_owned(),
            "test".to_owned(),
            "--manifest-path".to_owned(),
            "core/Cargo.toml".to_owned(),
            "--locked".to_owned(),
            "-p".to_owned(),
            package_suite.package.clone(),
            "--lib".to_owned(),
        ];
        if !package_suite.features.is_empty() {
            argv.push("--features".to_owned());
            argv.push(package_suite.features.join(","));
        }
        argv.push("--".to_owned());
        argv.push(format!("--test-threads={threads}"));
        items.push(WindowsPlanItem {
            id: package_suite.id.clone(),
            package: package_suite.package.clone(),
            target: "lib".to_owned(),
            required_features: package_suite.features.clone(),
            timeout_seconds,
            serial_group: package_suite.serial_group.clone(),
            test_threads: package_suite.test_threads,
            default_full: package_suite.default_full,
            status: PlanStatus::Ready,
            commands: vec![WindowsPlannedCommand {
                is_receipt: false,
                test_name: None,
                argv,
                expected_markers: vec![],
                expected_marker_patterns: vec![],
            }],
            policy: None,
        });
    }

    if items.is_empty() {
        return Err("windows selection matched zero suites".to_owned());
    }

    Ok(WindowsPlan { items })
}

pub fn resolve_default_controls() -> Result<BTreeMap<String, bool>, String> {
    let mut controls = BTreeMap::new();
    for name in [
        "JOURNAL_WIN_CI_RUN_BACKUP",
        "JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST",
        "JOURNAL_WIN_CI_RUN_RFDETR",
        "JOURNAL_WIN_CI_RUN_ONNX_BINDING",
    ] {
        match std::env::var(name) {
            Ok(val) => {
                if val == "1" {
                    controls.insert(name.to_owned(), true);
                } else if val == "0" || val.is_empty() {
                    controls.insert(name.to_owned(), false);
                } else {
                    return Err(format!(
                        "invalid control variable {name}={val:?}; must be 0 or 1"
                    ));
                }
            }
            Err(_) => {
                controls.insert(name.to_owned(), false);
            }
        }
    }
    Ok(controls)
}

pub fn resolve_default_probes() -> BTreeMap<String, bool> {
    let mut probes = BTreeMap::new();

    // native-restic & native-rclone
    let restic_ok = std::env::var("SOLSTONE_NATIVE_RESTIC")
        .ok()
        .map(|p| is_existing_absolute_file(&p))
        .unwrap_or(false);
    probes.insert("native-restic".to_owned(), restic_ok);

    let rclone_ok = std::env::var("SOLSTONE_NATIVE_RCLONE")
        .ok()
        .map(|p| is_existing_absolute_file(&p))
        .unwrap_or(false);
    probes.insert("native-rclone".to_owned(), rclone_ok);

    // rfdetr-pin
    let rfdetr_ok = std::env::var("SOLSTONE_WINDOWS_TEST_PIN")
        .ok()
        .map(|p| is_existing_absolute_file(&p))
        .unwrap_or(false);
    probes.insert("rfdetr-pin".to_owned(), rfdetr_ok);

    // onnx-runtime
    let onnx_pin_ok = std::env::var("SOLSTONE_WINDOWS_TEST_PIN")
        .ok()
        .map(|p| is_existing_absolute_file(&p))
        .unwrap_or(false);
    let onnx_dylib_ok = std::env::var("ORT_DYLIB_PATH")
        .ok()
        .map(|p| is_existing_absolute_file(&p))
        .unwrap_or(false);
    probes.insert("onnx-runtime".to_owned(), onnx_pin_ok && onnx_dylib_ok);

    // cloud-files-api
    #[cfg(windows)]
    {
        let cloud_ok = probe_windows_cloud_api();
        probes.insert("cloud-files-api".to_owned(), cloud_ok);
    }
    #[cfg(not(windows))]
    {
        probes.insert("cloud-files-api".to_owned(), false);
    }

    probes
}

fn is_existing_absolute_file(path_str: &str) -> bool {
    let path = Path::new(path_str);
    if !path.is_absolute() {
        return false;
    }
    path.is_file()
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn probe_windows_cloud_api() -> bool {
    use std::ffi::CString;
    unsafe extern "system" {
        fn LoadLibraryA(lpLibFileName: *const i8) -> *mut std::ffi::c_void;
        fn GetProcAddress(
            hModule: *mut std::ffi::c_void,
            lpProcName: *const i8,
        ) -> *mut std::ffi::c_void;
        fn FreeLibrary(hLibModule: *mut std::ffi::c_void) -> i32;
    }
    let lib_name = CString::new("cldapi.dll").unwrap();
    let proc_name = CString::new("CfRegisterSyncRoot").unwrap();
    // SAFETY: both names are NUL-terminated and the DLL handle is freed only
    // after the symbol-presence query; no function pointer is invoked.
    unsafe {
        let handle = LoadLibraryA(lib_name.as_ptr());
        if handle.is_null() {
            return false;
        }
        let proc = GetProcAddress(handle, proc_name.as_ptr());
        let found = !proc.is_null();
        FreeLibrary(handle);
        found
    }
}

pub trait ProcessTree {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>>;
    fn kill_tree(&mut self) -> std::io::Result<()>;
}

pub struct StandardProcessTree {
    child: Child,
    #[cfg(windows)]
    _job: windows_job::JobHandle,
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows_job {
    // SAFETY: handles are uniquely owned here; buffers are zeroed Win32 PODs
    // with exact sizes. A borrowed Child handle stays alive through each call.
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectBasicAccountingInformation, JobObjectExtendedLimitInformation,
        QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
    };
    use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

    pub struct JobHandle(HANDLE);
    impl Drop for JobHandle {
        fn drop(&mut self) {
            unsafe {
                if !self.0.is_null() {
                    CloseHandle(self.0);
                }
            }
        }
    }

    pub fn create_kill_on_close_job() -> std::io::Result<JobHandle> {
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let res = SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const _,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            if res == 0 {
                CloseHandle(job);
                return Err(std::io::Error::last_os_error());
            }
            Ok(JobHandle(job))
        }
    }

    pub fn assign_child(job: &JobHandle, child: &std::process::Child) -> std::io::Result<()> {
        unsafe {
            let res = AssignProcessToJobObject(job.0, child.as_raw_handle() as HANDLE);
            if res == 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        }
    }

    pub fn terminate_job(job: &JobHandle) -> std::io::Result<()> {
        unsafe {
            let res = TerminateJobObject(job.0, 1);
            if res == 0 {
                return Err(std::io::Error::last_os_error());
            }
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            loop {
                let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = std::mem::zeroed();
                if QueryInformationJobObject(
                    job.0,
                    JobObjectBasicAccountingInformation,
                    &mut info as *mut _ as *mut _,
                    std::mem::size_of_val(&info) as u32,
                    std::ptr::null_mut(),
                ) == 0
                {
                    return Err(std::io::Error::last_os_error());
                }
                if info.ActiveProcesses == 0 {
                    return Ok(());
                }
                if std::time::Instant::now() >= deadline {
                    return Err(std::io::Error::other(format!(
                        "job cleanup left {} active processes",
                        info.ActiveProcesses
                    )));
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
    }

    pub fn resume_initial_thread(pid: u32) -> std::io::Result<()> {
        // Command creates the process suspended. Its initial thread cannot
        // spawn descendants before the job assignment has succeeded.
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
            if snapshot == INVALID_HANDLE_VALUE {
                return Err(std::io::Error::last_os_error());
            }
            let mut entry: THREADENTRY32 = std::mem::zeroed();
            entry.dwSize = std::mem::size_of_val(&entry) as u32;
            let mut present = Thread32First(snapshot, &mut entry);
            let mut thread_id = None;
            while present != 0 {
                if entry.th32OwnerProcessID == pid {
                    thread_id = Some(entry.th32ThreadID);
                    break;
                }
                entry.dwSize = std::mem::size_of_val(&entry) as u32;
                present = Thread32Next(snapshot, &mut entry);
            }
            CloseHandle(snapshot);
            let thread_id = thread_id
                .ok_or_else(|| std::io::Error::other("suspended process has no initial thread"))?;
            let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, thread_id);
            if thread.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            let previous = ResumeThread(thread);
            let error = if previous == u32::MAX {
                Some(std::io::Error::last_os_error())
            } else if previous != 1 {
                Some(std::io::Error::other(
                    "unexpected initial thread suspend count",
                ))
            } else {
                None
            };
            CloseHandle(thread);
            error.map_or(Ok(()), Err)
        }
    }
}

impl ProcessTree for StandardProcessTree {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    fn kill_tree(&mut self) -> std::io::Result<()> {
        #[cfg(windows)]
        {
            windows_job::terminate_job(&self._job)?;
            self.child.wait()?;
            Ok(())
        }
        #[cfg(unix)]
        {
            use nix::sys::signal::{Signal, killpg};
            use nix::unistd::Pid;
            let pid = self.child.id() as i32;
            let _ = killpg(Pid::from_raw(pid), Signal::SIGKILL);
            let _ = self.child.kill();
            Ok(())
        }
        #[cfg(not(any(windows, unix)))]
        {
            self.child.kill()
        }
    }
}

pub fn spawn_process_tree(command: &mut Command) -> std::io::Result<StandardProcessTree> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_SUSPENDED;
        let job = windows_job::create_kill_on_close_job()?;
        let mut child = command.creation_flags(CREATE_SUSPENDED).spawn()?;
        if let Err(err) = windows_job::assign_child(&job, &child)
            .and_then(|()| windows_job::resume_initial_thread(child.id()))
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err(err);
        }
        Ok(StandardProcessTree { child, _job: job })
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
        let child = command.spawn()?;
        Ok(StandardProcessTree { child })
    }
    #[cfg(not(any(windows, unix)))]
    {
        let child = command.spawn()?;
        Ok(StandardProcessTree { child })
    }
}

pub fn wait_bounded(
    tree: &mut dyn ProcessTree,
    timeout: Duration,
    mut now: impl FnMut() -> Instant,
    park: impl Fn(Duration),
) -> Result<ExitStatus, String> {
    let start = now();
    loop {
        match tree.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                if now().duration_since(start) >= timeout {
                    tree.kill_tree()
                        .map_err(|error| format!("timed out; tree cleanup failed: {error}"))?;
                    return Err("timed out".to_owned());
                }
                park(Duration::from_millis(50));
            }
            Err(err) => {
                tree.kill_tree().map_err(|error| {
                    format!("process wait error: {err}; tree cleanup failed: {error}")
                })?;
                return Err(format!("process wait error: {err}"));
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WindowsSuiteEvidenceRow {
    pub suite_id: String,
    pub disposition: WindowsDisposition,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exit_codes: Vec<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub log_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub executed_counts: Vec<usize>,
    pub commit: String,
    pub cargo_lock_sha256: String,
    pub invocation_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_sid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elevated: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rail_matched: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WindowsCoverageReport {
    pub schema: String,
    pub invocation_id: String,
    pub commit: String,
    pub cargo_lock_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_evidence: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud_sync_evidence: Option<String>,
    pub rows: Vec<WindowsSuiteEvidenceRow>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OwnerEvidenceSnapshot {
    pub schema: String,
    pub lease_schema: String,
    pub result_schema: String,
    pub nonce: String,
    pub result_nonce: String,
    pub expected_commit: String,
    pub expected_cargo_lock_sha256: String,
    pub expected_owner_account: String,
    pub expected_owner_sid: String,
    pub passed: bool,
    pub cargo_exit_code: i32,
    pub owner_sid: String,
    pub elevated: bool,
    pub ordinary_owner_marker: String,
    pub ordinary_owner_refs_marker: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceBinding {
    pub commit: String,
    pub cargo_lock_sha256: String,
    pub owner_account: Option<String>,
    pub prepared_owner_nonce: Option<String>,
}

pub fn verify_owner_credit(
    owner: &OwnerEvidenceSnapshot,
    binding: &SourceBinding,
    row_nonce: Option<&str>,
    required_features: &[String],
) -> Result<(), String> {
    let prepared_nonce = binding
        .prepared_owner_nonce
        .as_deref()
        .ok_or_else(|| "missing prepared owner nonce".to_owned())?;
    if prepared_nonce.is_empty() {
        return Err("prepared owner nonce is empty".to_owned());
    }
    if owner.nonce != prepared_nonce {
        return Err("owner lease nonce does not match prepared nonce".to_owned());
    }
    if owner.result_nonce != prepared_nonce {
        return Err("owner result nonce does not match prepared nonce".to_owned());
    }
    let rn = row_nonce.ok_or_else(|| "missing evidence row nonce".to_owned())?;
    if rn != prepared_nonce {
        return Err("evidence row nonce does not match prepared nonce".to_owned());
    }
    if owner.lease_schema != OWNER_RAIL_LEASE_SCHEMA {
        return Err(format!(
            "invalid owner lease schema {:?}",
            owner.lease_schema
        ));
    }
    if owner.result_schema != OWNER_RAIL_RESULT_SCHEMA {
        return Err(format!(
            "invalid owner result schema {:?}",
            owner.result_schema
        ));
    }
    if owner.expected_commit != binding.commit {
        return Err("owner commit mismatch".to_owned());
    }
    if owner.expected_cargo_lock_sha256 != binding.cargo_lock_sha256 {
        return Err("owner lock mismatch".to_owned());
    }
    if let Some(expected_account) = &binding.owner_account
        && &owner.expected_owner_account != expected_account
    {
        return Err("owner account mismatch".to_owned());
    }
    if owner.owner_sid != owner.expected_owner_sid {
        return Err("owner sid does not match expected owner sid".to_owned());
    }
    if owner.elevated {
        return Err("ordinary owner token attestation is elevated".to_owned());
    }
    if !owner.passed || owner.cargo_exit_code != 0 {
        return Err("ordinary owner rail failed".to_owned());
    }
    if owner.ordinary_owner_marker != "JOURNAL_WIN_CI_ORDINARY_OWNER_CONTROL=passed" {
        return Err("missing ordinary owner control marker".to_owned());
    }
    if owner.ordinary_owner_refs_marker != "JOURNAL_WIN_CI_ORDINARY_OWNER_REFS=passed" {
        return Err("missing ordinary owner refs marker".to_owned());
    }
    if required_features != ["test-hooks"] {
        return Err("ordinary owner required features must be test-hooks".to_owned());
    }
    Ok(())
}

pub fn host_evidence_for_control(
    control: &str,
    plan: &WindowsPlan,
    coverage: &WindowsCoverageReport,
) -> Result<Option<String>, String> {
    let mut matching_item = None;
    for item in &plan.items {
        if let Some(ref policy) = item.policy
            && let Some(ref opt_in) = policy.opt_in
            && opt_in.control == control
        {
            matching_item = Some(item);
            break;
        }
    }
    let item = match matching_item {
        Some(i) => i,
        None => return Ok(None),
    };

    let row = coverage
        .rows
        .iter()
        .find(|r| r.suite_id == item.id)
        .ok_or_else(|| {
            format!(
                "suite {}: missing evidence row for control {control}",
                item.id
            )
        })?;

    match control {
        "JOURNAL_WIN_CI_RUN_BACKUP" => match row.disposition {
            WindowsDisposition::OptedOut => Ok(Some("not-run".to_owned())),
            WindowsDisposition::Passed => Ok(Some("executed/pass".to_owned())),
            _ => Err(format!(
                "suite {}: invalid disposition {:?} for backup control",
                item.id, row.disposition
            )),
        },
        "JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST" => match row.disposition {
            WindowsDisposition::OptedOut => Ok(Some("skipped".to_owned())),
            WindowsDisposition::Passed => Ok(Some("passed".to_owned())),
            _ => Err(format!(
                "suite {}: invalid disposition {:?} for cloud sync control",
                item.id, row.disposition
            )),
        },
        _ => Ok(None),
    }
}

pub fn parse_executed_count(output: &str) -> usize {
    let re =
        Regex::new(r"(?m)^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;")
            .unwrap();
    let mut count = 0;
    for cap in re.captures_iter(output) {
        let passed: usize = cap[1].parse().unwrap_or(0);
        let failed: usize = cap[2].parse().unwrap_or(0);
        count = passed + failed;
    }
    count
}

/// Requires each expected marker, and each expected pattern, on exactly one
/// output line.
///
/// A marker or pattern is matched against a line suffix, not the whole line.
/// Suites run with `--nocapture`, so a marker printed by a test can land after
/// text that is not yet newline-terminated: libtest's own `test <name> ... `
/// progress prefix, or another test thread's unfinished result line. A
/// marker's `println!` is one locked write that ends in its newline, so
/// nothing can follow it on its line; only a prefix can be glued on.
/// A pattern is tried against every suffix of a line, so one anchored with
/// `^` matches where the expected text begins, after any glued prefix.
pub fn verify_command_output(
    output: &str,
    expected_markers: &[String],
    expected_patterns: &[String],
) -> Result<(), String> {
    for marker in expected_markers {
        let count = output
            .lines()
            .map(|l| l.trim_end_matches('\r'))
            .filter(|l| l.ends_with(marker.as_str()))
            .count();
        if count != 1 {
            return Err(format!(
                "expected exactly one occurrence of marker {:?}, found {count}",
                marker
            ));
        }
    }
    for pat in expected_patterns {
        let re = Regex::new(pat).map_err(|e| e.to_string())?;
        let count = output
            .lines()
            .map(|l| l.trim_end_matches('\r'))
            .filter(|l| (0..=l.len()).any(|i| l.is_char_boundary(i) && re.is_match(&l[i..])))
            .count();
        if count != 1 {
            return Err(format!(
                "expected exactly one match for pattern {:?}, found {count}",
                pat
            ));
        }
    }
    Ok(())
}

pub fn judge(
    plan: &WindowsPlan,
    coverage: &WindowsCoverageReport,
    owner_evidence: Option<&OwnerEvidenceSnapshot>,
    binding: &SourceBinding,
) -> Result<(), String> {
    if plan.items.is_empty() {
        return Err("plan is empty".to_owned());
    }
    if coverage.schema != WINDOWS_COVERAGE_SCHEMA {
        return Err(format!(
            "invalid coverage schema {:?}; expected {WINDOWS_COVERAGE_SCHEMA}",
            coverage.schema
        ));
    }
    if coverage.commit != binding.commit {
        return Err(format!(
            "coverage commit mismatch: expected {}, actual {}",
            binding.commit, coverage.commit
        ));
    }
    if coverage.cargo_lock_sha256 != binding.cargo_lock_sha256 {
        return Err(format!(
            "coverage Cargo.lock digest mismatch: expected {}, actual {}",
            binding.cargo_lock_sha256, coverage.cargo_lock_sha256
        ));
    }

    let mut row_map = BTreeMap::new();
    for row in &coverage.rows {
        if row_map.insert(row.suite_id.clone(), row).is_some() {
            return Err(format!("duplicate coverage row for suite {}", row.suite_id));
        }
    }

    for item in &plan.items {
        let row = row_map
            .get(&item.id)
            .ok_or_else(|| format!("suite {}: missing evidence row in coverage report", item.id))?;

        if row.commit != binding.commit || row.cargo_lock_sha256 != binding.cargo_lock_sha256 {
            return Err(format!("suite {}: stale evidence binding", item.id));
        }
        if row.invocation_id != coverage.invocation_id {
            return Err(format!("suite {}: invocation id mismatch", item.id));
        }
        if row.features != item.required_features {
            return Err(format!(
                "suite {}: feature set mismatch: expected {:?}, found {:?}",
                item.id, item.required_features, row.features
            ));
        }

        match item.status {
            PlanStatus::OptedOut => {
                if row.disposition != WindowsDisposition::OptedOut {
                    return Err(format!(
                        "suite {}: expected opted-out disposition, found {:?}",
                        item.id, row.disposition
                    ));
                }
                continue;
            }
            PlanStatus::Blocked(ref token) => {
                return Err(format!(
                    "suite {}: blocked due to missing require {token}",
                    item.id
                ));
            }
            PlanStatus::Ready => {}
        }

        match row.disposition {
            WindowsDisposition::Passed => {}
            WindowsDisposition::Failed => {
                return Err(format!("suite {}: failed execution", item.id));
            }
            WindowsDisposition::TimedOut => {
                return Err(format!("suite {}: timed out during execution", item.id));
            }
            WindowsDisposition::Blocked => {
                return Err(format!("suite {}: blocked disposition", item.id));
            }
            WindowsDisposition::OptedOut => {
                return Err(format!("suite {}: unexpectedly opted out", item.id));
            }
            WindowsDisposition::Unexecuted => {
                return Err(format!("suite {}: unexecuted disposition", item.id));
            }
        }

        let policy = item.policy.as_ref();
        let satisfaction = policy.map(|p| p.satisfaction.as_str()).unwrap_or("cargo");

        if satisfaction == "ordinary-owner" {
            let owner = owner_evidence.ok_or_else(|| {
                format!(
                    "suite {}: missing ordinary owner evidence snapshot",
                    item.id
                )
            })?;
            verify_owner_credit(
                owner,
                binding,
                row.nonce.as_deref(),
                &item.required_features,
            )
            .map_err(|e| format!("suite {}: {e}", item.id))?;
            continue;
        }

        // Check unlaunched filter hazard
        if let Some(pol) = policy {
            for unl in &pol.unlaunched {
                for cmd in &row.commands {
                    if cmd.contains(&format!("--exact {unl}"))
                        || cmd.contains(&format!("--exact \"{unl}\""))
                    {
                        return Err(format!(
                            "suite {}: executed unlaunched filter hazard {unl}",
                            item.id
                        ));
                    }
                }
            }
        }

        if satisfaction == "cargo"
            || (satisfaction == "receipts" && policy.map(|p| p.body).unwrap_or(false))
        {
            let body_count = row.executed_counts.first().copied().unwrap_or(0);
            if body_count == 0 {
                return Err(format!(
                    "suite {}: body cargo run executed 0 tests",
                    item.id
                ));
            }
        }

        if satisfaction == "receipts" {
            let pol = policy.unwrap();
            let receipt_start_idx = if pol.body { 1 } else { 0 };
            if row.executed_counts.len() < receipt_start_idx + pol.tests.len() {
                return Err(format!(
                    "suite {}: missing receipt command evidence",
                    item.id
                ));
            }
            for (i, test) in pol.tests.iter().enumerate() {
                let count = row.executed_counts[receipt_start_idx + i];
                if count != 1 {
                    return Err(format!(
                        "suite {} test {}: executed count must be 1, found {count}",
                        item.id, test.name
                    ));
                }
            }
        }
    }

    let expected_backup = host_evidence_for_control("JOURNAL_WIN_CI_RUN_BACKUP", plan, coverage)?;
    if coverage.backup_evidence != expected_backup {
        return Err(format!(
            "backup evidence mismatch: expected {:?}, found {:?}",
            expected_backup, coverage.backup_evidence
        ));
    }
    let expected_cloud =
        host_evidence_for_control("JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST", plan, coverage)?;
    if coverage.cloud_sync_evidence != expected_cloud {
        return Err(format!(
            "cloud sync evidence mismatch: expected {:?}, found {:?}",
            expected_cloud, coverage.cloud_sync_evidence
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ci::{PackageSuite, load_registry};

    fn test_fixture_registry() -> Registry {
        Registry {
            version: 1,
            sets: vec![
                "component".to_owned(),
                "differential".to_owned(),
                "race".to_owned(),
                "live".to_owned(),
            ],
            areas: vec!["test".to_owned()],
            platforms: vec!["linux".to_owned(), "windows".to_owned()],
            prerequisites: vec!["cargo-cache".to_owned(), "host-tools".to_owned()],
            serial_groups: vec![],
            runtimes: vec!["none".to_owned()],
            timeouts: BTreeMap::from([("standard".to_owned(), 600), ("quick".to_owned(), 120)]),
            suites: vec![
                Suite {
                    id: "pkg-a::test_win".to_owned(),
                    package: "pkg-a".to_owned(),
                    target: "test_win".to_owned(),
                    set: "component".to_owned(),
                    areas: vec!["test".to_owned()],
                    platforms: vec!["windows".to_owned()],
                    prerequisites: vec!["cargo-cache".to_owned()],
                    timeout: "standard".to_owned(),
                    serial_group: None,
                    default_full: true,
                    required_features: vec!["test-hooks".to_owned()],
                    runtime: "none".to_owned(),
                    test_threads: None,
                    windows: None,
                },
                Suite {
                    id: "pkg-b::test_linux".to_owned(),
                    package: "pkg-b".to_owned(),
                    target: "test_linux".to_owned(),
                    set: "component".to_owned(),
                    areas: vec!["test".to_owned()],
                    platforms: vec!["linux".to_owned()],
                    prerequisites: vec!["cargo-cache".to_owned()],
                    timeout: "standard".to_owned(),
                    serial_group: None,
                    default_full: true,
                    required_features: vec![],
                    runtime: "none".to_owned(),
                    test_threads: None,
                    windows: None,
                },
            ],
            package_suites: vec![],
            legs: vec![],
        }
    }

    #[test]
    fn synthetic_windows_suite_selected_and_linux_excluded() {
        let registry = test_fixture_registry();
        let plan = plan_windows(&registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        assert_eq!(plan.items.len(), 1);
        let item = &plan.items[0];
        assert_eq!(item.id, "pkg-a::test_win");
        assert_eq!(item.package, "pkg-a");
        assert_eq!(item.target, "test_win");
        assert_eq!(item.required_features, vec!["test-hooks"]);
    }

    fn package_suite(package: &str, platforms: &[&str], features: &[&str]) -> PackageSuite {
        PackageSuite {
            id: format!("package::{package}"),
            package: package.to_owned(),
            set: "component".to_owned(),
            areas: vec!["test".to_owned()],
            platforms: platforms.iter().map(|p| (*p).to_owned()).collect(),
            prerequisites: vec!["cargo-cache".to_owned()],
            timeout: "standard".to_owned(),
            serial_group: None,
            default_full: false,
            runtime: "none".to_owned(),
            features: features.iter().map(|f| (*f).to_owned()).collect(),
            test_threads: None,
        }
    }

    #[test]
    fn package_suite_listing_windows_runs_its_library_tests() {
        let mut registry = test_fixture_registry();
        registry.package_suites = vec![
            package_suite("pkg-w", &["linux", "windows"], &["full-tests"]),
            package_suite("pkg-l", &["linux"], &[]),
        ];
        let plan = plan_windows(&registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        let ids: Vec<_> = plan.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, ["pkg-a::test_win", "package::pkg-w"]);
        let item = &plan.items[1];
        assert_eq!(item.status, PlanStatus::Ready);
        assert_eq!(item.required_features, vec!["full-tests"]);
        assert_eq!(item.timeout_seconds, 600);
        assert_eq!(item.commands.len(), 1);
        assert_eq!(
            item.commands[0].argv,
            [
                "cargo",
                "test",
                "--manifest-path",
                "core/Cargo.toml",
                "--locked",
                "-p",
                "pkg-w",
                "--lib",
                "--features",
                "full-tests",
                "--",
                "--test-threads=1",
            ]
        );
    }

    fn captured_package_batch() -> WindowsPackageBatch {
        WindowsPackageBatch {
            packages: vec![
                "solstone-core-about".to_owned(),
                "solstone-core-memory-original".to_owned(),
            ],
            package_features: BTreeMap::from([
                ("solstone-core-about".to_owned(), vec![]),
                ("solstone-core-memory-original".to_owned(), vec![]),
            ]),
            timeout_seconds: 600,
            forbids_installed_payload_fixture_pin: true,
        }
    }

    #[test]
    fn package_batches_group_features_and_keep_the_total_existing_timeout_budget() {
        let mut registry = test_fixture_registry();
        registry.package_suites = vec![
            package_suite("first", &["windows"], &[]),
            package_suite("second", &["windows"], &["full-tests"]),
            package_suite("third", &["windows"], &[]),
            package_suite("fourth", &["windows"], &["full-tests", "test-hooks"]),
        ];
        let mut plan = plan_windows(&registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        plan.items
            .iter_mut()
            .find(|i| i.package == "third")
            .unwrap()
            .timeout_seconds = 1200;
        let batches = windows_package_batches(&plan, &WorkspaceMetadata::default());
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0].packages, ["first", "third"]);
        assert_eq!(batches[0].timeout_seconds, 1800);
        assert_eq!(batches[1].packages, ["second", "fourth"]);
        assert_eq!(batches[1].package_features["second"], ["full-tests"]);
        assert_eq!(
            batches[1].package_features["fourth"],
            ["full-tests", "test-hooks"]
        );
        assert_eq!(
            batches[1].feature_specs(),
            [
                "second/full-tests",
                "fourth/full-tests",
                "fourth/test-hooks"
            ]
        );
        assert_eq!(
            plan.items
                .iter()
                .find(|i| i.package == "first")
                .unwrap()
                .timeout_seconds,
            600
        );
    }

    #[test]
    fn captured_cargo_artifacts_bind_executables_by_identity_instead_of_output_order() {
        let names =
            cargo_package_names(include_str!("fixtures/windows-package/metadata.json")).unwrap();
        let output = include_str!("fixtures/windows-package/artifacts.jsonl");
        let batch = captured_package_batch();
        let artifacts = package_test_artifacts(output, &names, &batch).unwrap();
        assert_eq!(artifacts.executables.len(), 2);
        assert!(artifacts.member_errors.is_empty());
        assert!(
            artifacts.executables["solstone-core-about"]
                .to_string_lossy()
                .contains("solstone_core_about-")
        );
        assert!(
            artifacts.executables["solstone-core-memory-original"]
                .to_string_lossy()
                .contains("solstone_core_memory_original-")
        );
        let missing = output
            .lines()
            .filter(|line| !line.contains("solstone-core-about"))
            .collect::<Vec<_>>()
            .join("\n");
        let artifacts = package_test_artifacts(&missing, &names, &batch).unwrap();
        assert!(!artifacts.executables.contains_key("solstone-core-about"));
        assert!(
            artifacts
                .executables
                .contains_key("solstone-core-memory-original")
        );
    }

    #[test]
    fn cargo_artifacts_end_before_test_output_that_contains_rust_assertion_blocks() {
        let names =
            cargo_package_names(include_str!("fixtures/windows-package/metadata.json")).unwrap();
        let output = include_str!("fixtures/windows-package/artifacts.jsonl");
        // Captured native Windows assertion output contains a Rust block beginning with `{`.
        let with_test_output = format!(
            "{output}\n{}",
            include_str!("fixtures/windows-package/windows-failure.stdout")
        );
        let batch = captured_package_batch();
        assert_eq!(
            package_test_artifacts(&with_test_output, &names, &batch).unwrap(),
            package_test_artifacts(output, &names, &batch).unwrap()
        );
    }

    #[test]
    fn captured_cargo_artifacts_refuse_duplicate_partial_unknown_and_isolate_wrong_feature_evidence()
     {
        let names =
            cargo_package_names(include_str!("fixtures/windows-package/metadata.json")).unwrap();
        let output = include_str!("fixtures/windows-package/artifacts.jsonl");
        let mut batch = captured_package_batch();
        let duplicate = format!("{}\n{output}", output.lines().next().unwrap());
        assert!(
            package_test_artifacts(&duplicate, &names, &batch)
                .unwrap_err()
                .contains("duplicate")
        );
        assert!(package_test_artifacts(&output[..output.len() / 2], &names, &batch).is_err());
        assert!(package_test_artifacts(output, &BTreeMap::new(), &batch).is_err());
        assert!(
            package_test_artifacts(
                &output.replace("\"success\": true", "\"success\": false"),
                &names,
                &batch
            )
            .is_err()
        );
        // Missing required feature on one member isolates the error to that member
        // while preserving verified sibling artifacts in the same batch.
        batch
            .package_features
            .get_mut("solstone-core-about")
            .unwrap()
            .push("full-tests".to_owned());
        let artifacts = package_test_artifacts(output, &names, &batch).unwrap();
        assert!(
            artifacts
                .member_errors
                .get("solstone-core-about")
                .is_some_and(|e| e.contains("features"))
        );
        assert!(!artifacts.executables.contains_key("solstone-core-about"));
        assert!(
            artifacts
                .executables
                .contains_key("solstone-core-memory-original")
        );
        assert_eq!(artifacts.rejected_executables.len(), 1);
    }

    #[test]
    fn real_suites_toml_loads_and_selects_expected_windows_suites() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let suites_path = manifest_dir.join("../../ci/suites.toml");
        let registry = load_registry(&suites_path).unwrap();
        let controls = BTreeMap::new();
        let probes = BTreeMap::new();
        let plan = plan_windows(&registry, &controls, &probes).unwrap();

        let plan_ids: BTreeSet<_> = plan.items.iter().map(|i| i.id.as_str()).collect();

        // Every default_full suite whose platforms contain windows must be in the plan
        for suite in &registry.suites {
            if suite.default_full && suite.platforms.iter().any(|p| p == "windows") {
                assert!(
                    plan_ids.contains(suite.id.as_str()),
                    "suite {} is default_full with windows platform but missing from plan",
                    suite.id
                );
            }
        }

        // A package suite that lists windows is a Windows run, not a label.
        for package_suite in &registry.package_suites {
            if package_suite.platforms.iter().any(|p| p == "windows") {
                assert!(
                    plan_ids.contains(package_suite.id.as_str()),
                    "package suite {} lists windows but is missing from plan",
                    package_suite.id
                );
            }
        }

        assert!(
            !plan_ids.contains("solstone-core::service_logs_cli"),
            "solstone-core::service_logs_cli must be absent from windows plan"
        );

        let backup = plan
            .items
            .iter()
            .find(|i| i.id == "solstone-core-offload::backup_native")
            .unwrap();
        assert_eq!(backup.status, PlanStatus::OptedOut);
        assert!(backup.commands.is_empty());

        let cloud = plan
            .items
            .iter()
            .find(|i| i.id == "solstone-core-journal-io::windows_cloud_sync_root_registration")
            .unwrap();
        assert_eq!(cloud.status, PlanStatus::OptedOut);
        assert!(cloud.commands.is_empty());

        let rfdetr = plan
            .items
            .iter()
            .find(|i| i.id == "solstone-core-describe::windows_rfdetr_consumers")
            .unwrap();
        assert_eq!(rfdetr.status, PlanStatus::OptedOut);

        let onnx = plan
            .items
            .iter()
            .find(|i| i.id == "solstone-core-speakers-onnx::windows_runtime_binding")
            .unwrap();
        assert_eq!(onnx.status, PlanStatus::OptedOut);
    }

    #[test]
    fn opt_in_tri_state_behavior() {
        // Test Backup, Cloud Files, and ONNX
        let mut registry = test_fixture_registry();
        registry.suites = vec![
            Suite {
                id: "backup_suite".to_owned(),
                package: "pkg-backup".to_owned(),
                target: "backup_target".to_owned(),
                set: "component".to_owned(),
                areas: vec!["test".to_owned()],
                platforms: vec!["windows".to_owned()],
                prerequisites: vec![],
                timeout: "standard".to_owned(),
                serial_group: None,
                default_full: true,
                required_features: vec![],
                runtime: "none".to_owned(),
                test_threads: None,
                windows: Some(WindowsPolicy {
                    satisfaction: "cargo".to_owned(),
                    opt_in: Some(WindowsOptIn {
                        control: "JOURNAL_WIN_CI_RUN_BACKUP".to_owned(),
                        requires: vec!["native-restic".to_owned(), "native-rclone".to_owned()],
                    }),
                    args: vec![],
                    markers: vec![],
                    marker_patterns: vec![],
                    body: false,
                    tests: vec![],
                    unlaunched: vec![],
                    acknowledgement: None,
                }),
            },
            Suite {
                id: "cloud_suite".to_owned(),
                package: "pkg-cloud".to_owned(),
                target: "cloud_target".to_owned(),
                set: "component".to_owned(),
                areas: vec!["test".to_owned()],
                platforms: vec!["windows".to_owned()],
                prerequisites: vec![],
                timeout: "standard".to_owned(),
                serial_group: None,
                default_full: true,
                required_features: vec![],
                runtime: "none".to_owned(),
                test_threads: None,
                windows: Some(WindowsPolicy {
                    satisfaction: "cargo".to_owned(),
                    opt_in: Some(WindowsOptIn {
                        control: "JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST".to_owned(),
                        requires: vec!["cloud-files-api".to_owned()],
                    }),
                    args: vec![],
                    markers: vec![],
                    marker_patterns: vec![],
                    body: false,
                    tests: vec![],
                    unlaunched: vec![],
                    acknowledgement: None,
                }),
            },
            Suite {
                id: "onnx_suite".to_owned(),
                package: "pkg-onnx".to_owned(),
                target: "onnx_target".to_owned(),
                set: "component".to_owned(),
                areas: vec!["test".to_owned()],
                platforms: vec!["windows".to_owned()],
                prerequisites: vec![],
                timeout: "standard".to_owned(),
                serial_group: None,
                default_full: true,
                required_features: vec![],
                runtime: "none".to_owned(),
                test_threads: None,
                windows: Some(WindowsPolicy {
                    satisfaction: "cargo".to_owned(),
                    opt_in: Some(WindowsOptIn {
                        control: "JOURNAL_WIN_CI_RUN_ONNX_BINDING".to_owned(),
                        requires: vec!["onnx-runtime".to_owned()],
                    }),
                    args: vec![],
                    markers: vec![],
                    marker_patterns: vec![],
                    body: false,
                    tests: vec![],
                    unlaunched: vec![],
                    acknowledgement: None,
                }),
            },
        ];

        // 1. Off -> OptedOut + empty commands
        let controls = BTreeMap::from([
            ("JOURNAL_WIN_CI_RUN_BACKUP".to_owned(), false),
            ("JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST".to_owned(), false),
            ("JOURNAL_WIN_CI_RUN_ONNX_BINDING".to_owned(), false),
        ]);
        let probes = BTreeMap::new();
        let plan = plan_windows(&registry, &controls, &probes).unwrap();
        for item in &plan.items {
            assert_eq!(item.status, PlanStatus::OptedOut);
            assert!(item.commands.is_empty());
        }

        // Host evidence mapping for opted out
        let cov_opt_out = WindowsCoverageReport {
            schema: WINDOWS_COVERAGE_SCHEMA.to_owned(),
            invocation_id: "inv".to_owned(),
            commit: "c".to_owned(),
            cargo_lock_sha256: "l".to_owned(),
            backup_evidence: None,
            cloud_sync_evidence: None,
            rows: vec![
                WindowsSuiteEvidenceRow {
                    suite_id: "backup_suite".to_owned(),
                    disposition: WindowsDisposition::OptedOut,
                    commands: vec![],
                    exit_codes: vec![],
                    log_paths: vec![],
                    features: vec![],
                    executed_counts: vec![],
                    commit: "c".to_owned(),
                    cargo_lock_sha256: "l".to_owned(),
                    invocation_id: "inv".to_owned(),
                    nonce: None,
                    owner_account: None,
                    owner_sid: None,
                    elevated: None,
                    rail_matched: None,
                },
                WindowsSuiteEvidenceRow {
                    suite_id: "cloud_suite".to_owned(),
                    disposition: WindowsDisposition::OptedOut,
                    commands: vec![],
                    exit_codes: vec![],
                    log_paths: vec![],
                    features: vec![],
                    executed_counts: vec![],
                    commit: "c".to_owned(),
                    cargo_lock_sha256: "l".to_owned(),
                    invocation_id: "inv".to_owned(),
                    nonce: None,
                    owner_account: None,
                    owner_sid: None,
                    elevated: None,
                    rail_matched: None,
                },
                WindowsSuiteEvidenceRow {
                    suite_id: "onnx_suite".to_owned(),
                    disposition: WindowsDisposition::OptedOut,
                    commands: vec![],
                    exit_codes: vec![],
                    log_paths: vec![],
                    features: vec![],
                    executed_counts: vec![],
                    commit: "c".to_owned(),
                    cargo_lock_sha256: "l".to_owned(),
                    invocation_id: "inv".to_owned(),
                    nonce: None,
                    owner_account: None,
                    owner_sid: None,
                    elevated: None,
                    rail_matched: None,
                },
            ],
        };
        assert_eq!(
            host_evidence_for_control("JOURNAL_WIN_CI_RUN_BACKUP", &plan, &cov_opt_out).unwrap(),
            Some("not-run".to_owned())
        );
        assert_eq!(
            host_evidence_for_control("JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST", &plan, &cov_opt_out)
                .unwrap(),
            Some("skipped".to_owned())
        );

        // Host evidence mapping for passed
        let mut cov_pass = cov_opt_out.clone();
        cov_pass.rows[0].disposition = WindowsDisposition::Passed;
        cov_pass.rows[1].disposition = WindowsDisposition::Passed;
        assert_eq!(
            host_evidence_for_control("JOURNAL_WIN_CI_RUN_BACKUP", &plan, &cov_pass).unwrap(),
            Some("executed/pass".to_owned())
        );
        assert_eq!(
            host_evidence_for_control("JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST", &plan, &cov_pass)
                .unwrap(),
            Some("passed".to_owned())
        );

        // Blocked is an error and does not produce a pass string
        let mut cov_blocked = cov_opt_out.clone();
        cov_blocked.rows[0].disposition = WindowsDisposition::Blocked;
        assert!(
            host_evidence_for_control("JOURNAL_WIN_CI_RUN_BACKUP", &plan, &cov_blocked).is_err()
        );

        // 2. On + Probe missing -> Blocked + empty commands
        let controls = BTreeMap::from([
            ("JOURNAL_WIN_CI_RUN_BACKUP".to_owned(), true),
            ("JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST".to_owned(), true),
            ("JOURNAL_WIN_CI_RUN_ONNX_BINDING".to_owned(), true),
        ]);
        let probes = BTreeMap::from([
            ("native-restic".to_owned(), true),
            ("native-rclone".to_owned(), false), // backup missing rclone
            ("cloud-files-api".to_owned(), false),
            ("onnx-runtime".to_owned(), false),
        ]);
        let plan = plan_windows(&registry, &controls, &probes).unwrap();
        assert!(matches!(plan.items[0].status, PlanStatus::Blocked(_)));
        assert!(plan.items[0].commands.is_empty());
        assert!(matches!(plan.items[1].status, PlanStatus::Blocked(_)));
        assert!(plan.items[1].commands.is_empty());
        assert!(matches!(plan.items[2].status, PlanStatus::Blocked(_)));
        assert!(plan.items[2].commands.is_empty());

        // 3. On + Probes present -> Ready + non-empty commands
        let probes = BTreeMap::from([
            ("native-restic".to_owned(), true),
            ("native-rclone".to_owned(), true),
            ("cloud-files-api".to_owned(), true),
            ("onnx-runtime".to_owned(), true),
        ]);
        let plan = plan_windows(&registry, &controls, &probes).unwrap();
        assert_eq!(plan.items[0].status, PlanStatus::Ready);
        assert!(!plan.items[0].commands.is_empty());
        assert_eq!(plan.items[1].status, PlanStatus::Ready);
        assert!(!plan.items[1].commands.is_empty());
        assert_eq!(plan.items[2].status, PlanStatus::Ready);
        assert!(!plan.items[2].commands.is_empty());
    }

    #[test]
    fn invalid_policies_fail_validation() {
        let mut suite = test_fixture_registry().suites[0].clone();

        // Unknown satisfaction
        let bad_sat = WindowsPolicy {
            satisfaction: "magic".to_owned(),
            opt_in: None,
            args: vec![],
            markers: vec![],
            marker_patterns: vec![],
            body: false,
            tests: vec![],
            unlaunched: vec![],
            acknowledgement: None,
        };
        assert!(
            validate_windows_policy(&suite, &bad_sat)
                .unwrap_err()
                .contains("unknown satisfaction magic")
        );

        // Receipt name duplicated into unlaunched
        let bad_unl = WindowsPolicy {
            satisfaction: "receipts".to_owned(),
            opt_in: None,
            args: vec![],
            markers: vec![],
            marker_patterns: vec![],
            body: false,
            tests: vec![WindowsReceiptTest {
                name: "hazard_test".to_owned(),
                lines: vec![],
                line_patterns: vec![],
            }],
            unlaunched: vec!["hazard_test".to_owned()],
            acknowledgement: None,
        };
        assert!(
            validate_windows_policy(&suite, &bad_unl)
                .unwrap_err()
                .contains("also declared unlaunched")
        );

        // Platform mismatch
        suite.platforms = vec!["linux".to_owned()];
        assert!(
            validate_windows_policy(&suite, &bad_sat)
                .unwrap_err()
                .contains("platforms does not include windows")
        );
    }

    #[test]
    fn judge_matrix_cases() {
        let registry = test_fixture_registry();
        let plan = plan_windows(&registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        let binding = SourceBinding {
            commit: "abcdef0123456789abcdef0123456789abcdef01".to_owned(),
            cargo_lock_sha256: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                .to_owned(),
            owner_account: Some("LOCAL_USER".to_owned()),
            prepared_owner_nonce: Some("nonce-123".to_owned()),
        };

        let valid_coverage = WindowsCoverageReport {
            schema: WINDOWS_COVERAGE_SCHEMA.to_owned(),
            invocation_id: "inv-1".to_owned(),
            commit: binding.commit.clone(),
            cargo_lock_sha256: binding.cargo_lock_sha256.clone(),
            backup_evidence: None,
            cloud_sync_evidence: None,
            rows: vec![WindowsSuiteEvidenceRow {
                suite_id: "pkg-a::test_win".to_owned(),
                disposition: WindowsDisposition::Passed,
                commands: vec!["cargo test ...".to_owned()],
                exit_codes: vec![0],
                log_paths: vec!["log.txt".to_owned()],
                features: vec!["test-hooks".to_owned()],
                executed_counts: vec![5],
                commit: binding.commit.clone(),
                cargo_lock_sha256: binding.cargo_lock_sha256.clone(),
                invocation_id: "inv-1".to_owned(),
                nonce: None,
                owner_account: None,
                owner_sid: None,
                elevated: None,
                rail_matched: None,
            }],
        };

        // 1. Valid passes
        assert!(judge(&plan, &valid_coverage, None, &binding).is_ok());

        // 2. Empty plan fails
        let empty_plan = WindowsPlan { items: vec![] };
        assert_eq!(
            judge(&empty_plan, &valid_coverage, None, &binding).unwrap_err(),
            "plan is empty"
        );

        // 3. Dropped row fails with suite name
        let mut cov = valid_coverage.clone();
        cov.rows.clear();
        assert!(
            judge(&plan, &cov, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: missing evidence row")
        );

        // 4. Timed-out fails with suite name
        let mut cov = valid_coverage.clone();
        cov.rows[0].disposition = WindowsDisposition::TimedOut;
        assert!(
            judge(&plan, &cov, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: timed out")
        );

        // 5. Unexecuted fails with suite name
        let mut cov = valid_coverage.clone();
        cov.rows[0].disposition = WindowsDisposition::Unexecuted;
        assert!(
            judge(&plan, &cov, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: unexecuted")
        );

        // 6. Plan status Blocked fails with suite name
        let mut blocked_plan = plan.clone();
        blocked_plan.items[0].status = PlanStatus::Blocked("missing-tool".to_owned());
        assert!(
            judge(&blocked_plan, &valid_coverage, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: blocked")
        );

        // 7. Invocation id mismatch fails with suite name
        let mut cov = valid_coverage.clone();
        cov.rows[0].invocation_id = "inv-other".to_owned();
        assert!(
            judge(&plan, &cov, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: invocation id mismatch")
        );

        // 8. Feature mismatch fails with suite name
        let mut cov = valid_coverage.clone();
        cov.rows[0].features = vec!["wrong-feature".to_owned()];
        assert!(
            judge(&plan, &cov, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: feature set mismatch")
        );

        // 9. Zero-test execution on plain cargo fails
        let mut cov = valid_coverage.clone();
        cov.rows[0].executed_counts = vec![0];
        assert!(
            judge(&plan, &cov, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: body cargo run executed 0 tests")
        );

        // 10. Stale commit fails
        let mut cov = valid_coverage.clone();
        cov.rows[0].commit = "stale_sha".to_owned();
        assert!(
            judge(&plan, &cov, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: stale evidence")
        );

        // 11. Failed disposition fails
        let mut cov = valid_coverage.clone();
        cov.rows[0].disposition = WindowsDisposition::Failed;
        assert!(
            judge(&plan, &cov, None, &binding)
                .unwrap_err()
                .contains("suite pkg-a::test_win: failed execution")
        );

        // 12. Ordinary owner matrix
        let mut owner_registry = test_fixture_registry();
        owner_registry.suites[0].windows = Some(WindowsPolicy {
            satisfaction: "ordinary-owner".to_owned(),
            opt_in: None,
            args: vec![],
            markers: vec![],
            marker_patterns: vec![],
            body: false,
            tests: vec![],
            unlaunched: vec![],
            acknowledgement: None,
        });
        let owner_plan = plan_windows(&owner_registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();

        let valid_owner_snapshot = OwnerEvidenceSnapshot {
            schema: "solstone.journal.win-owner-rail.evidence-snapshot.v1".to_owned(),
            lease_schema: OWNER_RAIL_LEASE_SCHEMA.to_owned(),
            result_schema: OWNER_RAIL_RESULT_SCHEMA.to_owned(),
            nonce: "nonce-123".to_owned(),
            result_nonce: "nonce-123".to_owned(),
            expected_commit: binding.commit.clone(),
            expected_cargo_lock_sha256: binding.cargo_lock_sha256.clone(),
            expected_owner_account: "LOCAL_USER".to_owned(),
            expected_owner_sid: "S-1-5-21-123".to_owned(),
            passed: true,
            cargo_exit_code: 0,
            owner_sid: "S-1-5-21-123".to_owned(),
            elevated: false,
            ordinary_owner_marker: "JOURNAL_WIN_CI_ORDINARY_OWNER_CONTROL=passed".to_owned(),
            ordinary_owner_refs_marker: "JOURNAL_WIN_CI_ORDINARY_OWNER_REFS=passed".to_owned(),
        };

        let mut owner_cov = valid_coverage.clone();
        owner_cov.rows[0].nonce = Some("nonce-123".to_owned());
        owner_cov.rows[0].owner_account = Some("LOCAL_USER".to_owned());
        owner_cov.rows[0].owner_sid = Some("S-1-5-21-123".to_owned());
        owner_cov.rows[0].elevated = Some(false);
        owner_cov.rows[0].rail_matched = Some(true);
        owner_cov.rows[0].executed_counts = vec![]; // empty counts for ordinary-owner

        // Valid owner passes
        assert!(
            judge(
                &owner_plan,
                &owner_cov,
                Some(&valid_owner_snapshot),
                &binding
            )
            .is_ok()
        );

        // Missing row nonce in coverage report fails
        let mut no_nonce_cov = owner_cov.clone();
        no_nonce_cov.rows[0].nonce = None;
        assert!(
            judge(
                &owner_plan,
                &no_nonce_cov,
                Some(&valid_owner_snapshot),
                &binding
            )
            .unwrap_err()
            .contains("suite pkg-a::test_win: missing evidence row nonce")
        );

        // Missing prepared nonce fails
        let binding_no_nonce = SourceBinding {
            commit: binding.commit.clone(),
            cargo_lock_sha256: binding.cargo_lock_sha256.clone(),
            owner_account: binding.owner_account.clone(),
            prepared_owner_nonce: None,
        };
        assert!(
            judge(
                &owner_plan,
                &owner_cov,
                Some(&valid_owner_snapshot),
                &binding_no_nonce
            )
            .unwrap_err()
            .contains("missing prepared owner nonce")
        );

        // Previous/different nonce fails
        let binding_diff_nonce = SourceBinding {
            commit: binding.commit.clone(),
            cargo_lock_sha256: binding.cargo_lock_sha256.clone(),
            owner_account: binding.owner_account.clone(),
            prepared_owner_nonce: Some("nonce-old".to_owned()),
        };
        assert!(
            judge(
                &owner_plan,
                &owner_cov,
                Some(&valid_owner_snapshot),
                &binding_diff_nonce
            )
            .unwrap_err()
            .contains("does not match prepared nonce")
        );

        // Result nonce different from lease nonce fails
        let mut bad_res_nonce = valid_owner_snapshot.clone();
        bad_res_nonce.result_nonce = "nonce-diff".to_owned();
        assert!(
            judge(&owner_plan, &owner_cov, Some(&bad_res_nonce), &binding)
                .unwrap_err()
                .contains("does not match prepared nonce")
        );

        // Owner account mismatch fails
        let mut bad_acct = valid_owner_snapshot.clone();
        bad_acct.expected_owner_account = "OTHER_USER".to_owned();
        assert!(
            judge(&owner_plan, &owner_cov, Some(&bad_acct), &binding)
                .unwrap_err()
                .contains("owner account mismatch")
        );

        // Owner sid mismatch fails
        let mut bad_sid = valid_owner_snapshot.clone();
        bad_sid.owner_sid = "S-1-5-21-999".to_owned();
        assert!(
            judge(&owner_plan, &owner_cov, Some(&bad_sid), &binding)
                .unwrap_err()
                .contains("owner sid does not match expected owner sid")
        );

        // Elevated token fails
        let mut bad_elev = valid_owner_snapshot.clone();
        bad_elev.elevated = true;
        assert!(
            judge(&owner_plan, &owner_cov, Some(&bad_elev), &binding)
                .unwrap_err()
                .contains("ordinary owner token attestation is elevated")
        );

        // Missing or wrong refs marker fails
        let mut bad_refs = valid_owner_snapshot.clone();
        bad_refs.ordinary_owner_refs_marker = "wrong".to_owned();
        assert!(
            judge(&owner_plan, &owner_cov, Some(&bad_refs), &binding)
                .unwrap_err()
                .contains("missing ordinary owner refs marker")
        );

        // 13. Ignored-only receipts (body = false)
        let mut receipts_registry = test_fixture_registry();
        receipts_registry.suites[0].windows = Some(WindowsPolicy {
            satisfaction: "receipts".to_owned(),
            opt_in: None,
            args: vec![],
            markers: vec![],
            marker_patterns: vec![],
            body: false,
            tests: vec![WindowsReceiptTest {
                name: "test_receipt".to_owned(),
                lines: vec![],
                line_patterns: vec![],
            }],
            unlaunched: vec![],
            acknowledgement: None,
        });
        let receipts_plan =
            plan_windows(&receipts_registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();

        // Zero count for receipt test fails
        let mut receipts_cov = valid_coverage.clone();
        receipts_cov.rows[0].executed_counts = vec![0];
        assert!(
            judge(&receipts_plan, &receipts_cov, None, &binding)
                .unwrap_err()
                .contains("executed count must be 1, found 0")
        );

        // Count 1 passes
        receipts_cov.rows[0].executed_counts = vec![1];
        assert!(judge(&receipts_plan, &receipts_cov, None, &binding).is_ok());

        // Unlaunched filter hazard fails
        receipts_registry.suites[0].windows = Some(WindowsPolicy {
            satisfaction: "receipts".to_owned(),
            opt_in: None,
            args: vec![],
            markers: vec![],
            marker_patterns: vec![],
            body: false,
            tests: vec![WindowsReceiptTest {
                name: "test_receipt".to_owned(),
                lines: vec![],
                line_patterns: vec![],
            }],
            unlaunched: vec![
                "process::backup_native_job_helper".to_owned(),
                "windows_service_capture::native_capture_child".to_owned(),
            ],
            acknowledgement: None,
        });
        let hazard_plan =
            plan_windows(&receipts_registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        let mut hazard_cov = receipts_cov.clone();
        hazard_cov.rows[0].commands =
            vec!["cargo test ... --exact process::backup_native_job_helper".to_owned()];
        assert!(
            judge(&hazard_plan, &hazard_cov, None, &binding)
                .unwrap_err()
                .contains("executed unlaunched filter hazard")
        );
        hazard_cov.rows[0].commands =
            vec!["cargo test ... --exact windows_service_capture::native_capture_child".to_owned()];
        assert!(
            judge(&hazard_plan, &hazard_cov, None, &binding)
                .unwrap_err()
                .contains("executed unlaunched filter hazard")
        );
    }

    struct FakeTree {
        calls: usize,
        killed: bool,
    }
    impl ProcessTree for FakeTree {
        fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
            self.calls += 1;
            Ok(None)
        }
        fn kill_tree(&mut self) -> std::io::Result<()> {
            self.killed = true;
            Ok(())
        }
    }

    const INSTALL_FILE_PROTOCOL_MARKER: &str = "JOURNAL_WIN_CI_INSTALL_FILE_PROTOCOL=admission/retry/sharing/reconciliation/cleanup/uncertainty/pass";

    #[test]
    fn verify_command_output_counts_a_marker_glued_after_another_tests_output() {
        // Captured from a native Windows run: the marker test's println landed
        // after the ignored test's unterminated result line.
        let output = "\r\nrunning 18 tests\r\n\
            test journal_win_ci_windows_install_file_protocol_marker ... ignored, source-origin marker for the native Windows gateJOURNAL_WIN_CI_INSTALL_FILE_PROTOCOL=admission/retry/sharing/reconciliation/cleanup/uncertainty/pass\r\n\
            \r\n\
            test install_file_protocol_receipt_marker ... ok\r\n\
            test cross_volume_refusal_cleans_the_held_source ... ok\r\n\
            \r\n\
            test result: ok. 17 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.06s\r\n";
        verify_command_output(output, &[INSTALL_FILE_PROTOCOL_MARKER.to_owned()], &[]).unwrap();
    }

    #[test]
    fn verify_command_output_requires_exactly_one_marker_line() {
        let marker = vec![INSTALL_FILE_PROTOCOL_MARKER.to_owned()];

        let missing = "test install_file_protocol_receipt_marker ... ok\r\n";
        let err = verify_command_output(missing, &marker, &[]).unwrap_err();
        assert!(err.contains("found 0"), "{err}");

        let repeated = format!(
            "{INSTALL_FILE_PROTOCOL_MARKER}\r\ntest a ... {INSTALL_FILE_PROTOCOL_MARKER}\r\n"
        );
        let err = verify_command_output(&repeated, &marker, &[]).unwrap_err();
        assert!(err.contains("found 2"), "{err}");

        // The marker must end its line; text after it is a different line.
        let not_a_suffix = format!("{INSTALL_FILE_PROTOCOL_MARKER}/extra\r\n");
        let err = verify_command_output(&not_a_suffix, &marker, &[]).unwrap_err();
        assert!(err.contains("found 0"), "{err}");
    }

    #[test]
    fn verify_command_output_matches_an_anchored_pattern_after_a_glued_prefix() {
        let patterns = vec!["^JOURNAL_WIN_CI_STAGED_OS=.+$".to_owned()];

        // A serial run writes libtest's progress prefix before the test body
        // prints, so the first receipt line can share that line.
        let glued = "test staged_protocol_covers_ntfs_and_refs ... JOURNAL_WIN_CI_STAGED_OS=Microsoft Windows [Version 10.0.26100.9457]\r\nok\r\n";
        verify_command_output(glued, &[], &patterns).unwrap();

        let missing = "test staged_protocol_covers_ntfs_and_refs ... ok\r\n";
        let err = verify_command_output(missing, &[], &patterns).unwrap_err();
        assert!(err.contains("found 0"), "{err}");

        let repeated = "JOURNAL_WIN_CI_STAGED_OS=a\r\ntest x ... JOURNAL_WIN_CI_STAGED_OS=b\r\n";
        let err = verify_command_output(repeated, &[], &patterns).unwrap_err();
        assert!(err.contains("found 2"), "{err}");
    }

    #[test]
    fn fake_tree_timeout_kills_tree() {
        let mut tree = FakeTree {
            calls: 0,
            killed: false,
        };
        let start = Instant::now();
        let now = {
            let mut offset = Duration::ZERO;
            move || {
                let current = start + offset;
                offset += Duration::from_secs(10);
                current
            }
        };
        let res = wait_bounded(&mut tree, Duration::from_secs(5), now, |_| {});
        assert!(res.is_err());
        assert!(tree.killed);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn descendant_cleanup_on_timeout() {
        #[cfg(unix)]
        {
            use nix::sys::signal::{Signal, kill};
            use nix::unistd::Pid;

            let temp_dir = tempfile::tempdir().unwrap();
            let pid_file = temp_dir.path().join("child.pid");
            let script = format!("sleep 100 & echo $! > {}; wait", pid_file.display());
            let mut cmd = Command::new("sh");
            cmd.args(["-c", &script]);
            let mut tree = spawn_process_tree(&mut cmd).unwrap();

            // The shell creates the pid file before it writes the pid, so wait
            // for a complete line rather than for the file.
            let start = Instant::now();
            let pid_str = loop {
                let text = std::fs::read_to_string(&pid_file).unwrap_or_default();
                if text.ends_with('\n') || start.elapsed() >= Duration::from_secs(5) {
                    break text;
                }
                std::thread::sleep(Duration::from_millis(50));
            };
            let grandchild_pid: i32 = pid_str.trim().parse().unwrap();

            let res = wait_bounded(
                &mut tree,
                Duration::from_millis(100),
                Instant::now,
                std::thread::sleep,
            );
            assert!(res.is_err());

            // Assert grandchild is dead (kill -0 fails)
            let poll_start = Instant::now();
            let mut is_alive = true;
            while poll_start.elapsed() < Duration::from_secs(3) {
                if kill(Pid::from_raw(grandchild_pid), None).is_err() {
                    is_alive = false;
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }

            if is_alive {
                let _ = kill(Pid::from_raw(grandchild_pid), Signal::SIGKILL);
                panic!("grandchild process {grandchild_pid} was not killed on timeout");
            }
        }
    }

    fn integration_suite_fixture(package: &str, target: &str, features: &[&str]) -> Suite {
        Suite {
            id: format!("{package}::{target}"),
            package: package.to_owned(),
            target: target.to_owned(),
            set: "component".to_owned(),
            areas: vec!["test".to_owned()],
            platforms: vec!["windows".to_owned()],
            prerequisites: vec!["cargo-cache".to_owned()],
            timeout: "standard".to_owned(),
            serial_group: None,
            default_full: true,
            required_features: features.iter().map(|s| (*s).to_owned()).collect(),
            runtime: "none".to_owned(),
            test_threads: None,
            windows: None,
        }
    }

    #[test]
    fn transitive_closure_separates_multi_hop_feature_leak_and_shares_non_conflicting_suites() {
        let meta = parse_workspace_metadata(
            r#"{
                "packages": [
                    {
                        "id": "pkg-a",
                        "name": "pkg-a",
                        "manifest_path": "/ws/pkg-a/Cargo.toml",
                        "features": {},
                        "dependencies": [
                            { "name": "pkg-c", "kind": "dev", "features": ["test-hooks"], "uses_default_features": true }
                        ],
                        "targets": [{ "name": "suite_a", "kind": ["test"] }]
                    },
                    {
                        "id": "pkg-c",
                        "name": "pkg-c",
                        "manifest_path": "/ws/pkg-c/Cargo.toml",
                        "features": { "test-hooks": ["pkg-b/test-hooks"] },
                        "dependencies": [
                            { "name": "pkg-b", "kind": null, "features": [], "uses_default_features": true }
                        ],
                        "targets": []
                    },
                    {
                        "id": "pkg-b",
                        "name": "pkg-b",
                        "manifest_path": "/ws/pkg-b/Cargo.toml",
                        "features": { "test-hooks": [] },
                        "dependencies": [],
                        "targets": [{ "name": "suite_b", "kind": ["test"] }]
                    },
                    {
                        "id": "pkg-d",
                        "name": "pkg-d",
                        "manifest_path": "/ws/pkg-d/Cargo.toml",
                        "features": {},
                        "dependencies": [],
                        "targets": [{ "name": "suite_d", "kind": ["test"] }]
                    }
                ]
            }"#,
        )
        .unwrap();

        let mut registry = test_fixture_registry();
        registry.suites = vec![
            integration_suite_fixture("pkg-b", "suite_b", &[]),
            integration_suite_fixture("pkg-a", "suite_a", &[]),
            integration_suite_fixture("pkg-d", "suite_d", &[]),
        ];
        let plan = plan_windows(&registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        let batches = windows_integration_batches(&plan, &meta);
        assert_eq!(batches.len(), 2, "{batches:?}");
        // pkg-b and pkg-d do not conflict and share a batch; pkg-a is isolated
        // because its 2-hop closure activates pkg-b/test-hooks.
        let batch_b = batches
            .iter()
            .find(|b| b.suite_ids.contains(&"pkg-b::suite_b".to_owned()))
            .unwrap();
        assert!(batch_b.suite_ids.contains(&"pkg-d::suite_d".to_owned()));
        assert!(!batch_b.suite_ids.contains(&"pkg-a::suite_a".to_owned()));
    }

    #[test]
    fn integration_batches_isolate_target_name_collisions_and_windows_cfg_filters_unix_dev_deps() {
        let meta = parse_workspace_metadata(
            r#"{
                "packages": [
                    {
                        "id": "pkg-x",
                        "name": "pkg-x",
                        "manifest_path": "/ws/pkg-x/Cargo.toml",
                        "features": {},
                        "dependencies": [
                            { "name": "pkg-y", "kind": "dev", "target": "cfg(unix)", "features": ["test-hooks"], "uses_default_features": true }
                        ],
                        "targets": [{ "name": "shared_name", "kind": ["test"] }]
                    },
                    {
                        "id": "pkg-y",
                        "name": "pkg-y",
                        "manifest_path": "/ws/pkg-y/Cargo.toml",
                        "features": { "test-hooks": [] },
                        "dependencies": [],
                        "targets": [
                            { "name": "shared_name", "kind": ["test"] },
                            { "name": "other_name", "kind": ["test"] }
                        ]
                    },
                    {
                        "id": "pkg-z",
                        "name": "pkg-z",
                        "manifest_path": "/ws/pkg-z/Cargo.toml",
                        "features": {},
                        "dependencies": [
                            { "name": "pkg-y", "kind": "dev", "target": "cfg(unix)", "features": ["test-hooks"], "uses_default_features": true }
                        ],
                        "targets": [{ "name": "unique_z", "kind": ["test"] }]
                    }
                ]
            }"#,
        )
        .unwrap();

        let mut registry = test_fixture_registry();
        registry.suites = vec![
            integration_suite_fixture("pkg-x", "shared_name", &[]),
            integration_suite_fixture("pkg-y", "other_name", &[]),
            integration_suite_fixture("pkg-z", "unique_z", &[]),
        ];
        let plan = plan_windows(&registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        let batches = windows_integration_batches(&plan, &meta);
        // pkg-x and pkg-y must be separated because pkg-y has an unplanned `shared_name` target.
        // pkg-z's dev-dep on pkg-y/test-hooks is cfg(unix), so it is ignored on Windows and shares with pkg-y or pkg-x.
        assert_eq!(batches.len(), 2, "{batches:?}");
        for batch in &batches {
            assert!(
                !(batch.packages.contains(&"pkg-x".to_owned())
                    && batch.packages.contains(&"pkg-y".to_owned())),
                "colliding target name must separate pkg-x and pkg-y: {batch:?}"
            );
        }
    }

    #[test]
    fn integration_artifacts_isolate_per_target_errors_and_fail_closed_on_sensitive_feature_leaks()
    {
        let names = BTreeMap::from([
            ("pkg-a".to_owned(), "pkg-a".to_owned()),
            (
                INSTALLED_PAYLOAD_PACKAGE.to_owned(),
                INSTALLED_PAYLOAD_PACKAGE.to_owned(),
            ),
        ]);
        let batch = WindowsIntegrationBatch {
            suite_ids: vec!["pkg-a::target_a".to_owned(), "pkg-a::target_b".to_owned()],
            packages: vec!["pkg-a".to_owned()],
            targets: vec!["target_a".to_owned(), "target_b".to_owned()],
            suite_targets: vec![
                ("pkg-a".to_owned(), "target_a".to_owned()),
                ("pkg-a".to_owned(), "target_b".to_owned()),
            ],
            suite_features: BTreeMap::from([
                (
                    ("pkg-a".to_owned(), "target_a".to_owned()),
                    vec!["full-tests".to_owned()],
                ),
                (
                    ("pkg-a".to_owned(), "target_b".to_owned()),
                    vec!["full-tests".to_owned()],
                ),
            ]),
            timeout_seconds: 120,
            forbids_installed_payload_fixture_pin: true,
        };

        // target_a lacks required feature, target_b has it -> isolated to target_a.
        let missing_feat_jsonl = r#"{"reason":"compiler-artifact","package_id":"pkg-a","target":{"kind":["test"],"name":"target_a"},"profile":{"test":true},"features":[],"executable":"/bin/target_a"}
{"reason":"compiler-artifact","package_id":"pkg-a","target":{"kind":["test"],"name":"target_b"},"profile":{"test":true},"features":["full-tests"],"executable":"/bin/target_b"}
{"reason":"build-finished","success":true}"#;
        let parsed = integration_test_artifacts(missing_feat_jsonl, &names, &batch).unwrap();
        assert!(
            parsed
                .member_errors
                .contains_key(&("pkg-a".to_owned(), "target_a".to_owned()))
        );
        assert!(
            parsed
                .executables
                .contains_key(&("pkg-a".to_owned(), "target_b".to_owned()))
        );
        assert_eq!(parsed.rejected_executables.len(), 1);

        // target_a activates unexpected test-hooks while target_b does not -> isolated to target_a.
        let unexpected_hooks_jsonl = r#"{"reason":"compiler-artifact","package_id":"pkg-a","target":{"kind":["test"],"name":"target_a"},"profile":{"test":true},"features":["full-tests","test-hooks"],"executable":"/bin/target_a"}
{"reason":"compiler-artifact","package_id":"pkg-a","target":{"kind":["test"],"name":"target_b"},"profile":{"test":true},"features":["full-tests"],"executable":"/bin/target_b"}
{"reason":"build-finished","success":true}"#;
        let parsed = integration_test_artifacts(unexpected_hooks_jsonl, &names, &batch).unwrap();
        assert!(
            parsed
                .member_errors
                .get(&("pkg-a".to_owned(), "target_a".to_owned()))
                .is_some_and(|e| e.contains("unexpected sensitive feature test-hooks"))
        );
        assert!(
            parsed
                .executables
                .contains_key(&("pkg-a".to_owned(), "target_b".to_owned()))
        );

        // solstone-core-installed-payload activating test-fixture-pin in a non-pin batch fails closed.
        let pin_leak_jsonl = r#"{"reason":"compiler-artifact","package_id":"solstone-core-installed-payload","target":{"kind":["lib"],"name":"solstone-core-installed-payload"},"profile":{"test":false},"features":["test-fixture-pin"],"executable":null}
{"reason":"compiler-artifact","package_id":"pkg-a","target":{"kind":["test"],"name":"target_b"},"profile":{"test":true},"features":["full-tests"],"executable":"/bin/target_b"}
{"reason":"build-finished","success":true}"#;
        assert!(
            integration_test_artifacts(pin_leak_jsonl, &names, &batch)
                .unwrap_err()
                .contains("test-fixture-pin")
        );

        // Unplanned test target artifact fails closed.
        let unplanned_jsonl = r#"{"reason":"compiler-artifact","package_id":"pkg-a","target":{"kind":["test"],"name":"unplanned_target"},"profile":{"test":true},"features":["full-tests"],"executable":"/bin/unplanned"}
{"reason":"build-finished","success":true}"#;
        assert!(
            integration_test_artifacts(unplanned_jsonl, &names, &batch)
                .unwrap_err()
                .contains("unexpected integration test artifact")
        );
    }

    #[test]
    fn prebuilt_fixture_resolver_validates_strict_mode_paths_and_digests_without_env_mutation() {
        use crate::ci::prebuilt_fixtures::{
            REQUIRE_PREBUILT_ENV, resolve_prebuilt_fixture_with_env,
        };
        use sha2::{Digest, Sha256};
        use std::ffi::OsString;

        let dir = tempfile::tempdir().unwrap();
        let bin_path = dir.path().join("solstone-core.exe");
        std::fs::write(&bin_path, b"synthetic-fixture-bytes-v1").unwrap();
        let valid_digest = format!("{:x}", Sha256::digest(b"synthetic-fixture-bytes-v1"));

        let lookup = |pairs: &[(&str, &str)]| {
            let map: BTreeMap<String, OsString> = pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
                .collect();
            move |key: &str| map.get(key).cloned()
        };

        // Non-strict & unset -> Ok(None)
        assert_eq!(
            resolve_prebuilt_fixture_with_env("solstone-core", "solstone-core", lookup(&[]))
                .unwrap(),
            None
        );
        // Strict & unset -> Err
        assert!(
            resolve_prebuilt_fixture_with_env(
                "solstone-core",
                "solstone-core",
                lookup(&[(REQUIRE_PREBUILT_ENV, "1")])
            )
            .is_err()
        );
        // Invalid strict values -> Err
        for bad in ["0", "true", "yes", " 1"] {
            assert!(
                resolve_prebuilt_fixture_with_env(
                    "solstone-core",
                    "solstone-core",
                    lookup(&[(REQUIRE_PREBUILT_ENV, bad)])
                )
                .is_err(),
                "expected invalid strict flag {bad:?} to fail"
            );
        }

        let bin_str = bin_path.to_str().unwrap();
        // Valid absolute file + matching lowercase 64-hex SHA-256 -> Ok(Some)
        let resolved = resolve_prebuilt_fixture_with_env(
            "solstone-core",
            "solstone-core",
            lookup(&[
                (REQUIRE_PREBUILT_ENV, "1"),
                ("SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE", bin_str),
                (
                    "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256",
                    &valid_digest,
                ),
            ]),
        )
        .unwrap()
        .unwrap();
        assert_eq!(resolved, (bin_path.clone(), valid_digest.clone()));

        // Partial env (path only / digest only) -> Err
        assert!(
            resolve_prebuilt_fixture_with_env(
                "solstone-core",
                "solstone-core",
                lookup(&[("SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE", bin_str)])
            )
            .is_err()
        );
        assert!(
            resolve_prebuilt_fixture_with_env(
                "solstone-core",
                "solstone-core",
                lookup(&[(
                    "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256",
                    &valid_digest
                )])
            )
            .is_err()
        );

        // Relative path -> Err
        assert!(
            resolve_prebuilt_fixture_with_env(
                "solstone-core",
                "solstone-core",
                lookup(&[
                    ("SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE", "relative.exe"),
                    (
                        "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256",
                        &valid_digest
                    ),
                ])
            )
            .is_err()
        );

        // Missing file -> Err
        let missing = dir.path().join("absent.exe");
        assert!(
            resolve_prebuilt_fixture_with_env(
                "solstone-core",
                "solstone-core",
                lookup(&[
                    (
                        "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE",
                        missing.to_str().unwrap()
                    ),
                    (
                        "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256",
                        &valid_digest
                    ),
                ])
            )
            .is_err()
        );

        // Directory instead of file -> Err
        assert!(
            resolve_prebuilt_fixture_with_env(
                "solstone-core",
                "solstone-core",
                lookup(&[
                    (
                        "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE",
                        dir.path().to_str().unwrap()
                    ),
                    (
                        "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256",
                        &valid_digest
                    ),
                ])
            )
            .is_err()
        );

        // Uppercase, whitespace-padded, wrong-length hex -> Err
        for bad_hex in [
            valid_digest.to_ascii_uppercase(),
            format!(" {valid_digest}"),
            format!("{valid_digest}\n"),
            valid_digest[..63].to_owned(),
            format!("{valid_digest}0"),
        ] {
            assert!(
                resolve_prebuilt_fixture_with_env(
                    "solstone-core",
                    "solstone-core",
                    lookup(&[
                        ("SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE", bin_str),
                        ("SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256", &bad_hex),
                    ])
                )
                .is_err(),
                "expected bad digest {bad_hex:?} to fail"
            );
        }

        // Overwritten binary -> digest mismatch -> Err
        std::fs::write(&bin_path, b"tampered-fixture-bytes-v2").unwrap();
        assert!(
            resolve_prebuilt_fixture_with_env(
                "solstone-core",
                "solstone-core",
                lookup(&[
                    (REQUIRE_PREBUILT_ENV, "1"),
                    ("SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE", bin_str),
                    (
                        "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256",
                        &valid_digest
                    ),
                ])
            )
            .unwrap_err()
            .contains("digest mismatch")
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn real_workspace_windows_batches_stay_bounded_and_feature_isolated() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let core_manifest = manifest_dir.join("../../Cargo.toml");
        let suites_path = manifest_dir.join("../../ci/suites.toml");
        let registry = load_registry(&suites_path).unwrap();
        let output = crate::ci::cargo_environment::cargo_command(env!("CARGO"))
            .args([
                "metadata",
                "--manifest-path",
                core_manifest.to_str().unwrap(),
                "--locked",
                "--no-deps",
                "--format-version=1",
            ])
            .output()
            .expect("cargo metadata runs");
        assert!(
            output.status.success(),
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let meta = parse_workspace_metadata(&String::from_utf8(output.stdout).unwrap()).unwrap();
        let plan = plan_windows(&registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();

        let pkg_batches = windows_package_batches(&plan, &meta);
        assert!(
            !pkg_batches.is_empty() && pkg_batches.len() <= 4,
            "expected <= 4 Windows package batches, got {}",
            pkg_batches.len()
        );
        for batch in &pkg_batches {
            let closures: Vec<_> = batch
                .packages
                .iter()
                .map(|p| windows_feature_closure(&meta, p, &batch.package_features[p]))
                .collect();
            let any_pin = closures.iter().any(activates_installed_payload_pin);
            let any_non_pin = closures
                .iter()
                .any(depends_on_installed_payload_without_pin);
            assert!(
                !(any_pin && any_non_pin),
                "package batch mixed test-fixture-pin with non-pin installed-payload consumer: {batch:?}"
            );
        }

        let int_batches = windows_integration_batches(&plan, &meta);
        assert!(
            !int_batches.is_empty() && int_batches.len() <= 6,
            "expected <= 6 Windows integration batches, got {}",
            int_batches.len()
        );
        for batch in &int_batches {
            let items: Vec<_> = batch
                .suite_ids
                .iter()
                .map(|id| plan.items.iter().find(|i| &i.id == id).unwrap())
                .collect();
            let closures: Vec<_> = items
                .iter()
                .map(|item| windows_feature_closure(&meta, &item.package, &item.required_features))
                .collect();
            let any_pin = closures.iter().any(activates_installed_payload_pin);
            let any_non_pin = closures
                .iter()
                .any(depends_on_installed_payload_without_pin);
            assert!(
                !(any_pin && any_non_pin),
                "integration batch mixed test-fixture-pin with non-pin consumer: {batch:?}"
            );
            for item in &items {
                if item.required_features.is_empty() {
                    for closure in &closures {
                        assert!(
                            !closure
                                .features
                                .get(&item.package)
                                .is_some_and(|fs| fs.contains("test-hooks")),
                            "batch activated test-hooks on default integration suite {}: {batch:?}",
                            item.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn plan_windows_aligns_package_test_threads_and_leaves_integration_items_none() {
        let mut reg = test_fixture_registry();
        reg.suites[0].test_threads = Some(4);
        reg.package_suites = vec![
            crate::ci::PackageSuite {
                id: "package::pkg-four".into(),
                package: "pkg-four".into(),
                set: "component".into(),
                areas: vec!["a".into()],
                platforms: vec!["windows".into()],
                prerequisites: vec![],
                timeout: "quick".into(),
                default_full: true,
                runtime: "none".into(),
                features: vec![],
                serial_group: None,
                test_threads: Some(4),
            },
            crate::ci::PackageSuite {
                id: "package::pkg-default".into(),
                package: "pkg-default".into(),
                set: "component".into(),
                areas: vec!["a".into()],
                platforms: vec!["windows".into()],
                prerequisites: vec![],
                timeout: "quick".into(),
                default_full: true,
                runtime: "none".into(),
                features: vec![],
                serial_group: None,
                test_threads: None,
            },
            crate::ci::PackageSuite {
                id: "package::pkg-zero".into(),
                package: "pkg-zero".into(),
                set: "component".into(),
                areas: vec!["a".into()],
                platforms: vec!["windows".into()],
                prerequisites: vec![],
                timeout: "quick".into(),
                default_full: true,
                runtime: "none".into(),
                features: vec![],
                serial_group: None,
                test_threads: Some(0),
            },
        ];
        let plan = plan_windows(&reg, &BTreeMap::new(), &BTreeMap::new()).unwrap();
        let int_item = plan
            .items
            .iter()
            .find(|i| !is_package_suite(i))
            .expect("integration item");
        assert_eq!(int_item.test_threads, None);

        let four = plan
            .items
            .iter()
            .find(|i| i.id == "package::pkg-four")
            .unwrap();
        assert_eq!(four.test_threads, Some(4));
        assert_eq!(
            four.commands[0].argv.last().map(String::as_str),
            Some("--test-threads=4")
        );

        let def = plan
            .items
            .iter()
            .find(|i| i.id == "package::pkg-default")
            .unwrap();
        assert_eq!(def.test_threads, None);
        assert_eq!(
            def.commands[0].argv.last().map(String::as_str),
            Some("--test-threads=1")
        );

        let zero = plan
            .items
            .iter()
            .find(|i| i.id == "package::pkg-zero")
            .unwrap();
        assert_eq!(
            zero.commands[0].argv.last().map(String::as_str),
            Some("--test-threads=1"),
            "synthetic Some(0) must never emit --test-threads=0"
        );
    }
}
