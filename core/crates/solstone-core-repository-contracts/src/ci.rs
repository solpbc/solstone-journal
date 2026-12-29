// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use quote::ToTokens;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::visit::{self, Visit};

#[path = "../../../ci/cargo_environment.rs"]
pub mod cargo_environment;
#[path = "../../../ci/prebuilt_fixtures.rs"]
pub mod prebuilt_fixtures;

const CI_CARGO_ENVIRONMENT: [(&str, &str); 2] =
    [("CARGO_INCREMENTAL", "0"), ("CARGO_PROFILE_DEV_DEBUG", "0")];

pub fn pin_ci_cargo_environment(command: &mut Command) {
    command.envs(CI_CARGO_ENVIRONMENT);
    cargo_environment::clear_package_environment(command);
}

pub const HOST_EXCLUDES: &[&str] = &[
    "solstone-core-speakers-analyze",
    "solstone-core-speakers-onnx",
    "solstone-core-vad-analyze",
];

/// The feature that keeps a package's boundary-reaching tests out of the
/// routine gate and in the full gate.
pub const FULL_TESTS_FEATURE: &str = "full-tests";

/// The features every released journal is built with, one per line.
const SHIPPED_FEATURES_FILE: &str = "core/distribution/shipped-core-features.txt";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    pub version: u32,
    pub sets: Vec<String>,
    pub areas: Vec<String>,
    pub platforms: Vec<String>,
    pub prerequisites: Vec<String>,
    pub serial_groups: Vec<String>,
    pub runtimes: Vec<String>,
    pub timeouts: BTreeMap<String, u64>,
    #[serde(default)]
    pub suites: Vec<Suite>,
    #[serde(default)]
    pub package_suites: Vec<PackageSuite>,
    #[serde(default)]
    pub legs: Vec<Leg>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Suite {
    pub id: String,
    pub package: String,
    pub target: String,
    pub set: String,
    pub areas: Vec<String>,
    pub platforms: Vec<String>,
    #[serde(default)]
    pub prerequisites: Vec<String>,
    pub timeout: String,
    #[serde(default)]
    pub serial_group: Option<String>,
    pub default_full: bool,
    #[serde(default)]
    pub required_features: Vec<String>,
    pub runtime: String,
    /// Test threads for this suite's own binary. Absent means one, the
    /// default for every suite; a suite opts in only after repeated green
    /// runs at the declared count. It never lets two entries overlap: a
    /// serial group still runs its entries one at a time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_threads: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows: Option<crate::windows_suite::WindowsPolicy>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Leg {
    pub id: String,
    pub make_target: String,
    pub set: String,
    pub areas: Vec<String>,
    pub packages: Vec<String>,
    pub platforms: Vec<String>,
    #[serde(default)]
    pub prerequisites: Vec<String>,
    pub timeout: String,
    #[serde(default)]
    pub serial_group: Option<String>,
    pub default_full: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PackageSuite {
    pub id: String,
    pub package: String,
    pub set: String,
    pub areas: Vec<String>,
    pub platforms: Vec<String>,
    #[serde(default)]
    pub prerequisites: Vec<String>,
    pub timeout: String,
    #[serde(default)]
    pub serial_group: Option<String>,
    pub default_full: bool,
    pub runtime: String,
    /// Cargo features enabled when the package's library and binary tests
    /// run in the full gate. A package that gates tests behind `full-tests`
    /// names it here so those tests run somewhere.
    #[serde(default)]
    pub features: Vec<String>,
    /// Test threads for this package suite's test harnesses. Absent means one;
    /// a package opts in only after repeated green runs at the declared count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_threads: Option<u8>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CargoSuite {
    pub package: String,
    pub target: String,
    pub required_features: Vec<String>,
}

/// A leg that declares a scope (a workspace or package set) and does not
/// exercise all of it reports one `CoverageEntry` per sweep, naming how many
/// of the declared units were excluded and why. See
/// `rust-engineering-standard.md` § 3.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CoverageEntry {
    pub scope: String,
    pub declared: usize,
    pub excluded: usize,
    pub basis: String,
}

/// Environment variable the runner sets to a per-item path before spawning a
/// leg, so the leg can hand back structured coverage without the runner
/// re-parsing the leg's own log.
pub const COVERAGE_REPORT_PATH_ENV: &str = "SOLSTONE_CI_COVERAGE_PATH";

fn write_coverage_report_to_path(
    path: Option<&std::ffi::OsStr>,
    entries: &[CoverageEntry],
) -> Result<(), String> {
    let Some(path) = path else {
        return Ok(());
    };
    let json = serde_json::to_vec_pretty(entries).map_err(|error| error.to_string())?;
    fs::write(path, json).map_err(|error| {
        format!(
            "write CI coverage report {}: {error}",
            Path::new(path).display()
        )
    })
}

/// Writes a leg's coverage entries to the path the runner named in
/// `COVERAGE_REPORT_PATH_ENV`. A leg invoked directly, outside the runner
/// (no path set), is a no-op.
pub fn write_coverage_report(entries: &[CoverageEntry]) -> Result<(), String> {
    let path = std::env::var_os(COVERAGE_REPORT_PATH_ENV);
    write_coverage_report_to_path(path.as_deref(), entries)
}

/// Reads a leg's coverage report written via `write_coverage_report`. Coverage
/// is additive and never gates a leg's own verdict, so an absent or
/// unparseable report reads as `None` rather than an error.
pub fn read_coverage_report(path: &Path) -> Option<Vec<CoverageEntry>> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn load_registry(path: &Path) -> Result<Registry, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("read suite registry {}: {error}", path.display()))?;
    toml_edit::de::from_str(&text)
        .map_err(|error| format!("parse suite registry {}: {error}", path.display()))
}

pub fn validate_registry(repo: &Path, registry: &Registry) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    if registry.version != 1 {
        errors.push(format!(
            "unsupported registry version {}; expected 1",
            registry.version
        ));
    }
    validate_vocabulary("set", &registry.sets, &mut errors);
    validate_vocabulary("area", &registry.areas, &mut errors);
    validate_vocabulary("platform", &registry.platforms, &mut errors);
    validate_vocabulary("prerequisite", &registry.prerequisites, &mut errors);
    validate_vocabulary("serial group", &registry.serial_groups, &mut errors);
    validate_vocabulary("runtime", &registry.runtimes, &mut errors);
    if registry.timeouts.is_empty() {
        errors.push("timeout vocabulary is empty".to_owned());
    }
    for (name, seconds) in &registry.timeouts {
        if name.trim().is_empty() || *seconds == 0 {
            errors.push(format!("invalid timeout class {name:?}={seconds}"));
        }
    }

    let known_sets = registry.sets.iter().cloned().collect::<BTreeSet<_>>();
    let known_areas = registry.areas.iter().cloned().collect::<BTreeSet<_>>();
    let known_platforms = registry.platforms.iter().cloned().collect::<BTreeSet<_>>();
    let known_prereqs = registry
        .prerequisites
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let known_serial_groups = registry
        .serial_groups
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let known_runtimes = registry.runtimes.iter().cloned().collect::<BTreeSet<_>>();
    for required in ["differential", "race", "live"] {
        if !known_sets.contains(required) {
            errors.push(format!(
                "set vocabulary must explicitly include excluded lane {required}"
            ));
        }
    }
    let mut ids = BTreeSet::new();
    let mut registered = BTreeMap::new();
    let mut acknowledgement_owners: BTreeMap<&str, &str> = BTreeMap::new();

    for suite in &registry.suites {
        validate_entry(
            &suite.id,
            &suite.set,
            &suite.areas,
            &suite.platforms,
            &suite.prerequisites,
            &suite.timeout,
            &known_sets,
            &known_areas,
            &known_platforms,
            &known_prereqs,
            &registry.timeouts,
            &mut errors,
        );
        if !ids.insert(suite.id.clone()) {
            errors.push(format!("duplicate registry id {}", suite.id));
        }
        let expected_id = format!("{}::{}", suite.package, suite.target);
        if suite.id != expected_id {
            errors.push(format!(
                "suite {} id must be package::target ({expected_id})",
                suite.id
            ));
        }
        let key = (suite.package.clone(), suite.target.clone());
        if registered.insert(key.clone(), suite).is_some() {
            errors.push(format!(
                "Cargo integration target {}::{} is registered more than once",
                key.0, key.1
            ));
        }
        let mut features = suite.required_features.clone();
        features.sort();
        features.dedup();
        if features != suite.required_features {
            errors.push(format!(
                "suite {} required_features must be sorted and unique",
                suite.id
            ));
        }
        if suite
            .required_features
            .iter()
            .any(|feature| feature == "differential")
            && (suite.set != "differential" || suite.default_full)
        {
            errors.push(format!(
                "differential suite {} must use set=differential and default_full=false",
                suite.id
            ));
        }
        if let Some(group) = &suite.serial_group
            && !known_serial_groups.contains(group)
        {
            errors.push(format!(
                "suite {} uses unknown serial group {group}",
                suite.id
            ));
        }
        if let Some(threads) = suite.test_threads
            && !(2..=8).contains(&threads)
        {
            errors.push(format!(
                "suite {} test_threads must be between 2 and 8, or absent for one",
                suite.id
            ));
        }
        if !known_runtimes.contains(&suite.runtime) {
            errors.push(format!(
                "suite {} uses unknown runtime {}",
                suite.id, suite.runtime
            ));
        }
        if let Some(policy) = &suite.windows
            && let Err(err) = crate::windows_suite::validate_windows_policy(suite, policy)
        {
            errors.push(err);
        }
        // The Windows host check requires each acknowledgement key exactly
        // once, so two passing suites sharing one fail an otherwise green gate.
        if let Some(acknowledgement) = suite
            .windows
            .as_ref()
            .and_then(|policy| policy.acknowledgement.as_deref())
        {
            let key = acknowledgement
                .split_once('=')
                .map_or(acknowledgement, |(key, _)| key);
            if let Some(owner) = acknowledgement_owners.insert(key, &suite.id) {
                errors.push(format!(
                    "suite {}: Windows acknowledgement {key} is already emitted by suite {owner}",
                    suite.id
                ));
            }
        }
        validate_default_exclusion(&suite.id, &suite.set, suite.default_full, &mut errors);
    }
    // A key the gate script echoes itself would also reach the host check twice.
    if !acknowledgement_owners.is_empty() {
        match fs::read_to_string(repo.join("scripts/win-ci.cmd")) {
            Ok(script) => {
                for line in script.lines() {
                    let line = line.trim_start().trim_start_matches('@');
                    let Some(echoed) = line
                        .get(..5)
                        .filter(|word| word.eq_ignore_ascii_case("echo "))
                        .and_then(|_| line[5..].trim_start().split_once('='))
                    else {
                        continue;
                    };
                    if let Some(owner) = acknowledgement_owners.get(echoed.0) {
                        errors.push(format!(
                            "scripts/win-ci.cmd echoes Windows acknowledgement {} that suite {owner} already emits",
                            echoed.0
                        ));
                    }
                }
            }
            Err(error) => errors.push(format!(
                "read scripts/win-ci.cmd for Windows acknowledgements: {error}"
            )),
        }
    }

    let mut registered_packages = BTreeSet::new();
    for package_suite in &registry.package_suites {
        validate_entry(
            &package_suite.id,
            &package_suite.set,
            &package_suite.areas,
            &package_suite.platforms,
            &package_suite.prerequisites,
            &package_suite.timeout,
            &known_sets,
            &known_areas,
            &known_platforms,
            &known_prereqs,
            &registry.timeouts,
            &mut errors,
        );
        if !ids.insert(package_suite.id.clone()) {
            errors.push(format!("duplicate registry id {}", package_suite.id));
        }
        let expected_id = format!("package::{}", package_suite.package);
        if package_suite.id != expected_id {
            errors.push(format!(
                "package suite {} id must be package::name ({expected_id})",
                package_suite.id
            ));
        }
        if !registered_packages.insert(package_suite.package.clone()) {
            errors.push(format!(
                "workspace package {} has more than one package suite",
                package_suite.package
            ));
        }
        if let Some(group) = &package_suite.serial_group
            && !known_serial_groups.contains(group)
        {
            errors.push(format!(
                "package suite {} uses unknown serial group {group}",
                package_suite.id
            ));
        }
        if !known_runtimes.contains(&package_suite.runtime) {
            errors.push(format!(
                "package suite {} uses unknown runtime {}",
                package_suite.id, package_suite.runtime
            ));
        }
        if let Some(threads) = package_suite.test_threads
            && !(2..=8).contains(&threads)
        {
            errors.push(format!(
                "package suite {} test_threads must be between 2 and 8, or absent for one",
                package_suite.id
            ));
        }
        validate_default_exclusion(
            &package_suite.id,
            &package_suite.set,
            package_suite.default_full,
            &mut errors,
        );
    }

    for leg in &registry.legs {
        validate_entry(
            &leg.id,
            &leg.set,
            &leg.areas,
            &leg.platforms,
            &leg.prerequisites,
            &leg.timeout,
            &known_sets,
            &known_areas,
            &known_platforms,
            &known_prereqs,
            &registry.timeouts,
            &mut errors,
        );
        if !ids.insert(leg.id.clone()) {
            errors.push(format!("duplicate registry id {}", leg.id));
        }
        if leg.make_target.trim().is_empty() {
            errors.push(format!("leg {} has an empty make_target", leg.id));
        }
        if leg.packages.is_empty() {
            errors.push(format!(
                "leg {} must name at least one package selector",
                leg.id
            ));
        }
        if let Some(group) = &leg.serial_group
            && !known_serial_groups.contains(group)
        {
            errors.push(format!("leg {} uses unknown serial group {group}", leg.id));
        }
        validate_default_exclusion(&leg.id, &leg.set, leg.default_full, &mut errors);
    }

    let declared = workspace_package_features(repo).unwrap_or_else(|error| {
        errors.push(error);
        BTreeMap::new()
    });
    let shipped = shipped_features(repo).unwrap_or_else(|error| {
        errors.push(error);
        BTreeSet::new()
    });
    validate_package_features(registry, &declared, &shipped, &mut errors);

    match discover_workspace_packages(repo) {
        Ok(packages) => {
            for package in packages.difference(&registered_packages) {
                errors.push(format!("workspace package {package} has no package suite"));
            }
            for package in registered_packages.difference(&packages) {
                errors.push(format!("stale or unknown package suite {package}"));
            }
            let mut package_selectors = packages;
            package_selectors.insert("workspace".to_owned());
            for leg in &registry.legs {
                for package in &leg.packages {
                    if !package_selectors.contains(package) {
                        errors.push(format!(
                            "leg {} uses unknown package selector {package}",
                            leg.id
                        ));
                    }
                }
            }
        }
        Err(error) => errors.push(error),
    }

    if let Err(error) = validate_host_excludes(repo) {
        errors.push(error);
    }

    match discover_integration_suites(repo) {
        Ok(discovered) => {
            let discovered_map = discovered
                .into_iter()
                .map(|suite| ((suite.package.clone(), suite.target.clone()), suite))
                .collect::<BTreeMap<_, _>>();
            for (key, discovered_suite) in &discovered_map {
                match registered.get(key) {
                    None => errors.push(format!(
                        "unregistered Cargo integration target {}::{}",
                        key.0, key.1
                    )),
                    Some(registered_suite) => {
                        if !suite_features_match(
                            registered_suite,
                            discovered_suite,
                            declared.get(&key.0),
                        ) {
                            errors.push(format!(
                                "suite {} required_features {:?} do not cover Cargo requirements or add unsupported features beyond {:?}",
                                registered_suite.id,
                                registered_suite.required_features,
                                discovered_suite.required_features
                            ));
                        }
                    }
                }
            }
            for key in registered.keys() {
                if !discovered_map.contains_key(key) {
                    errors.push(format!(
                        "stale or unknown Cargo integration target {}::{}",
                        key.0, key.1
                    ));
                }
            }
        }
        Err(error) => errors.push(error),
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[allow(clippy::too_many_arguments)]
fn validate_entry(
    id: &str,
    set: &str,
    areas: &[String],
    platforms: &[String],
    prerequisites: &[String],
    timeout: &str,
    known_sets: &BTreeSet<String>,
    known_areas: &BTreeSet<String>,
    known_platforms: &BTreeSet<String>,
    known_prereqs: &BTreeSet<String>,
    timeouts: &BTreeMap<String, u64>,
    errors: &mut Vec<String>,
) {
    if id.trim().is_empty() {
        errors.push("registry entry has an empty id".to_owned());
    }
    if !known_sets.contains(set) {
        errors.push(format!("entry {id} uses unknown set {set}"));
    }
    validate_values(id, "area", areas, known_areas, errors);
    validate_values(id, "platform", platforms, known_platforms, errors);
    validate_values(id, "prerequisite", prerequisites, known_prereqs, errors);
    if !timeouts.contains_key(timeout) {
        errors.push(format!("entry {id} uses unknown timeout class {timeout}"));
    }
}

fn validate_values(
    id: &str,
    kind: &str,
    values: &[String],
    known: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    if values.is_empty() && kind != "prerequisite" {
        errors.push(format!("entry {id} has no {kind} values"));
    }
    let mut observed = BTreeSet::new();
    for value in values {
        if !known.contains(value) {
            errors.push(format!("entry {id} uses unknown {kind} {value}"));
        }
        if !observed.insert(value) {
            errors.push(format!("entry {id} repeats {kind} {value}"));
        }
    }
}

fn validate_vocabulary(kind: &str, values: &[String], errors: &mut Vec<String>) {
    let mut observed = BTreeSet::new();
    for value in values {
        if value.trim().is_empty() {
            errors.push(format!("{kind} vocabulary contains an empty value"));
        }
        if !observed.insert(value) {
            errors.push(format!("{kind} vocabulary repeats {value}"));
        }
    }
}

fn validate_default_exclusion(id: &str, set: &str, default_full: bool, errors: &mut Vec<String>) {
    if matches!(set, "differential" | "race" | "live") && default_full {
        errors.push(format!(
            "entry {id} in excluded set {set} cannot be default_full"
        ));
    }
    if set == "live" {
        errors.push(format!(
            "entry {id} attempts to automate the live lane; live validation is operator-only"
        ));
    }
}

pub fn discover_integration_suites(repo: &Path) -> Result<Vec<CargoSuite>, String> {
    let workspace_path = repo.join("core/Cargo.toml");
    let workspace = parse_toml(&workspace_path)?;
    let members = workspace
        .get("workspace")
        .and_then(|item| item.get("members"))
        .and_then(toml_edit::Item::as_array)
        .ok_or_else(|| {
            format!(
                "{} has no workspace.members array",
                workspace_path.display()
            )
        })?;
    let mut suites = BTreeSet::new();

    for member in members.iter() {
        let member = member
            .as_str()
            .ok_or_else(|| "workspace member is not a string".to_owned())?;
        if member.contains('*') || member.contains('?') || member.contains('[') {
            return Err(format!(
                "workspace member {member:?} is a glob; CI discovery requires explicit members"
            ));
        }
        let member_root = repo.join("core").join(member);
        let manifest_path = member_root.join("Cargo.toml");
        let manifest = parse_toml(&manifest_path)?;
        let package = manifest
            .get("package")
            .and_then(|item| item.get("name"))
            .and_then(toml_edit::Item::as_str)
            .ok_or_else(|| format!("{} has no package.name", manifest_path.display()))?
            .to_owned();
        let autotests = manifest
            .get("package")
            .and_then(|item| item.get("autotests"))
            .and_then(toml_edit::Item::as_bool)
            .unwrap_or(true);

        let mut explicit_names = BTreeSet::new();
        if let Some(tests) = manifest
            .get("test")
            .and_then(toml_edit::Item::as_array_of_tables)
        {
            for test in tests {
                let name = test
                    .get("name")
                    .and_then(toml_edit::Item::as_str)
                    .ok_or_else(|| {
                        format!("{} has [[test]] without name", manifest_path.display())
                    })?
                    .to_owned();
                let mut required_features = test
                    .get("required-features")
                    .and_then(toml_edit::Item::as_array)
                    .map(|array| {
                        array
                            .iter()
                            .filter_map(toml_edit::Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                required_features.sort();
                required_features.dedup();
                explicit_names.insert(name.clone());
                suites.insert(CargoSuite {
                    package: package.clone(),
                    target: name,
                    required_features,
                });
            }
        }

        if autotests {
            for name in automatic_test_names(&member_root.join("tests"))? {
                if !explicit_names.contains(&name) {
                    suites.insert(CargoSuite {
                        package: package.clone(),
                        target: name,
                        required_features: Vec::new(),
                    });
                }
            }
        }
    }

    Ok(suites.into_iter().collect())
}

// Cargo's requirements decide whether the entire target exists. The full
// run can also opt into tests inside a target available to plain cargo test.
fn suite_features_match(
    suite: &Suite,
    target: &CargoSuite,
    declared: Option<&BTreeSet<String>>,
) -> bool {
    let required = &target.required_features;
    required.iter().all(|f| suite.required_features.contains(f))
        && suite.required_features.iter().all(|f| {
            required.contains(f)
                || (suite.default_full
                    && !suite.platforms.iter().any(|platform| platform == "windows")
                    && matches!(f.as_str(), FULL_TESTS_FEATURE | "test-hooks")
                    && declared.is_some_and(|features| features.contains(f)))
        })
}

fn validate_package_features(
    registry: &Registry,
    declared: &BTreeMap<String, BTreeSet<String>>,
    shipped: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    for suite in &registry.package_suites {
        let known = declared.get(&suite.package);
        for feature in &suite.features {
            if !known.is_some_and(|features| features.contains(feature)) {
                errors.push(format!(
                    "package suite {} enables feature {feature}, which {} does not declare",
                    suite.id, suite.package
                ));
            }
        }
        if !suite.features.is_empty() && !suite.default_full {
            errors.push(format!(
                "package suite {} enables features but is not default_full, so its gated tests never run",
                suite.id
            ));
        }
        // Tests behind a feature run only where a suite turns it on, so a
        // suite that leaves out a shipped one passes without the code we ship.
        for feature in shipped {
            if known.is_some_and(|features| features.contains(feature))
                && !suite.features.contains(feature)
            {
                errors.push(format!(
                    "package suite {} leaves out {feature}, which released journals are built with ({SHIPPED_FEATURES_FILE})",
                    suite.id
                ));
            }
        }
    }
    for (package, features) in declared {
        let runs_full_tests = registry.package_suites.iter().any(|suite| {
            &suite.package == package
                && suite
                    .features
                    .iter()
                    .any(|feature| feature == FULL_TESTS_FEATURE)
        });
        if features.contains(FULL_TESTS_FEATURE)
            && !HOST_EXCLUDES.contains(&package.as_str())
            && !runs_full_tests
        {
            errors.push(format!(
                "{package} gates tests behind {FULL_TESTS_FEATURE} but no package suite enables it"
            ));
        }
    }
}

fn shipped_features(repo: &Path) -> Result<BTreeSet<String>, String> {
    let path = repo.join(SHIPPED_FEATURES_FILE);
    let text =
        fs::read_to_string(&path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let features = text
        .lines()
        .filter_map(|line| line.split('#').next())
        .map(str::trim)
        .filter(|feature| !feature.is_empty())
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    if features.is_empty() {
        return Err(format!("{} lists no features", path.display()));
    }
    Ok(features)
}

fn workspace_package_features(repo: &Path) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let workspace_path = repo.join("core/Cargo.toml");
    let workspace = parse_toml(&workspace_path)?;
    let members = workspace
        .get("workspace")
        .and_then(|item| item.get("members"))
        .and_then(toml_edit::Item::as_array)
        .ok_or_else(|| {
            format!(
                "{} has no workspace.members array",
                workspace_path.display()
            )
        })?;
    let mut packages = BTreeMap::new();
    for member in members.iter() {
        let member = member
            .as_str()
            .ok_or_else(|| "workspace member is not a string".to_owned())?;
        let manifest_path = repo.join("core").join(member).join("Cargo.toml");
        let manifest = parse_toml(&manifest_path)?;
        let package = manifest
            .get("package")
            .and_then(|item| item.get("name"))
            .and_then(toml_edit::Item::as_str)
            .ok_or_else(|| format!("{} has no package.name", manifest_path.display()))?;
        let features = manifest
            .get("features")
            .and_then(toml_edit::Item::as_table_like)
            .map(|table| table.iter().map(|(name, _)| name.to_owned()).collect())
            .unwrap_or_default();
        if packages.insert(package.to_owned(), features).is_some() {
            return Err(format!("workspace repeats package name {package}"));
        }
    }
    Ok(packages)
}

fn discover_workspace_packages(repo: &Path) -> Result<BTreeSet<String>, String> {
    Ok(workspace_package_features(repo)?.into_keys().collect())
}

fn validate_host_excludes(repo: &Path) -> Result<(), String> {
    let makefile = fs::read_to_string(repo.join("Makefile"))
        .map_err(|error| format!("read Makefile for RUST_HOST_EXCLUDES: {error}"))?;
    let declaration = makefile
        .lines()
        .find_map(|line| line.strip_prefix("RUST_HOST_EXCLUDES := "))
        .ok_or_else(|| "Makefile has no exact RUST_HOST_EXCLUDES declaration".to_owned())?;
    let words = declaration.split_whitespace().collect::<Vec<_>>();
    if words.len() % 2 != 0 || words.chunks_exact(2).any(|pair| pair[0] != "--exclude") {
        return Err("RUST_HOST_EXCLUDES must contain --exclude PACKAGE pairs".to_owned());
    }
    let observed = words
        .chunks_exact(2)
        .map(|pair| pair[1])
        .collect::<BTreeSet<_>>();
    let expected = HOST_EXCLUDES.iter().copied().collect::<BTreeSet<_>>();
    if observed == expected {
        Ok(())
    } else {
        Err(format!(
            "RUST_HOST_EXCLUDES {:?} does not match the routine scanner excludes {:?}",
            observed, expected
        ))
    }
}

/// Packages whose registry suite runs their `full-tests` feature in the full
/// gate. Only these may keep boundary-reaching tests behind that feature.
fn classified_full_test_packages(repo: &Path) -> Result<BTreeSet<String>, String> {
    let registry = load_registry(&repo.join("core/ci/suites.toml"))?;
    Ok(registry
        .package_suites
        .iter()
        .filter(|suite| {
            suite
                .features
                .iter()
                .any(|feature| feature == FULL_TESTS_FEATURE)
        })
        .map(|suite| suite.package.clone())
        .collect())
}

fn parse_toml(path: &Path) -> Result<toml_edit::DocumentMut, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("read manifest {}: {error}", path.display()))?;
    text.parse::<toml_edit::DocumentMut>()
        .map_err(|error| format!("parse manifest {}: {error}", path.display()))
}

fn automatic_test_names(tests_dir: &Path) -> Result<Vec<String>, String> {
    let entries = match fs::read_dir(tests_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("read {}: {error}", tests_dir.display())),
    };
    let mut names = BTreeSet::new();
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("read {} entry: {error}", tests_dir.display()))?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) == Some("rs") {
            if let Some(stem) = path.file_stem().and_then(|value| value.to_str()) {
                names.insert(stem.to_owned());
            }
        } else if path.is_dir()
            && path.join("main.rs").is_file()
            && let Some(name) = path.file_name().and_then(|value| value.to_str())
        {
            names.insert(name.to_owned());
        }
    }
    Ok(names.into_iter().collect())
}

pub fn scan_routine_boundaries(repo: &Path) -> Result<BTreeSet<String>, String> {
    let classified_packages = classified_full_test_packages(repo)?;
    let workspace_path = repo.join("core/Cargo.toml");
    let workspace = parse_toml(&workspace_path)?;
    let members = workspace
        .get("workspace")
        .and_then(|item| item.get("members"))
        .and_then(toml_edit::Item::as_array)
        .ok_or_else(|| {
            format!(
                "{} has no workspace.members array",
                workspace_path.display()
            )
        })?;
    let mut findings = BTreeSet::new();

    for member in members.iter() {
        let member = member
            .as_str()
            .ok_or_else(|| "workspace member is not a string".to_owned())?;
        let member_root = repo.join("core").join(member);
        let manifest = parse_toml(&member_root.join("Cargo.toml"))?;
        let package = manifest
            .get("package")
            .and_then(|item| item.get("name"))
            .and_then(toml_edit::Item::as_str)
            .ok_or_else(|| format!("{member} has no package.name"))?;
        if HOST_EXCLUDES.contains(&package) {
            continue;
        }
        let classified_package = classified_packages.contains(package);
        let (contexts, mut parsed) = module_contexts(&member_root, classified_package)?;
        let mut files = rust_files(&member_root.join("src"))?;
        for file in contexts.keys() {
            if !files.contains(file) {
                files.push(file.clone());
            }
        }
        for file in files {
            let context = contexts.get(&file).copied().unwrap_or_default();
            if context.exempt {
                continue;
            }
            let relative = file
                .strip_prefix(repo)
                .map_err(|error| format!("strip {}: {error}", file.display()))?
                .to_string_lossy()
                .replace('\\', "/");
            let syntax = match parsed.remove(&file) {
                Some(syntax) => syntax,
                None => {
                    let text = read_rust_file(&file)?;
                    if !may_reach_boundary(&text) {
                        continue;
                    }
                    parse_rust_text(&file, &text)?
                }
            };
            if classified_package && has_exact_classified_full_tests_cfg(&syntax.attrs) {
                continue;
            }
            let file_is_test = file.components().any(|part| part.as_os_str() == "tests")
                || file
                    .file_stem()
                    .and_then(|value| value.to_str())
                    .is_some_and(|name| name == "tests" || name.ends_with("_tests"));
            let mut visitor = RiskVisitor {
                package,
                relative: &relative,
                classified_package,
                test_scope: file_is_test || context.test,
                module_path: Vec::new(),
                process_command_aliases: vec![BTreeSet::new()],
                findings: &mut findings,
            };
            visitor.visit_file(&syntax);
        }
    }
    Ok(findings)
}

/// How a source file is reached from its crate roots: whether any module
/// declaration on the way is test-only, and whether one carries the classified
/// full-tests cfg. Each file is parsed alone, so without this a helper in a
/// file declared `#[cfg(test)] mod x;` would read as production code, and a file
/// pulled in by `#[path]` from outside `src/` would never be read at all.
#[derive(Clone, Copy, Default)]
struct ModuleContext {
    test: bool,
    exempt: bool,
}

fn read_rust_file(file: &Path) -> Result<String, String> {
    fs::read_to_string(file)
        .map_err(|error| format!("read Rust source {}: {error}", file.display()))
}

fn parse_rust_text(file: &Path, text: &str) -> Result<syn::File, String> {
    syn::parse_file(text).map_err(|error| format!("parse Rust source {}: {error}", file.display()))
}

/// Whether `text` may declare an out-of-line module (`mod name;`): the word
/// `mod`, then a name, then `;`, with only whitespace and comments between.
/// A file without one has no child module files, so it needn't be parsed to
/// walk the module tree. Anything that could be a name is taken as one.
pub(crate) fn may_declare_file_module(text: &str) -> bool {
    let continues_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut from = 0;
    while let Some(found) = text[from..].find("mod") {
        let start = from + found;
        from = start + "mod".len();
        if text[..start]
            .chars()
            .next_back()
            .is_some_and(continues_word)
        {
            continue;
        }
        let rest = &text[from..];
        if !rest.starts_with(|c: char| c.is_whitespace() || c == '/') {
            continue;
        }
        let rest = skip_trivia(rest);
        let name = rest
            .find(|c: char| c.is_whitespace() || matches!(c, ';' | '{' | '/'))
            .unwrap_or(rest.len());
        if name > 0 && skip_trivia(&rest[name..]).starts_with(';') {
            return true;
        }
    }
    false
}

/// `text` past leading whitespace and comments.
fn skip_trivia(mut text: &str) -> &str {
    loop {
        text = text.trim_start();
        if let Some(line) = text.strip_prefix("//") {
            text = line.find('\n').map_or("", |end| &line[end..]);
        } else if let Some(mut block) = text.strip_prefix("/*") {
            let mut depth = 1;
            while depth > 0 {
                let open = block.find("/*");
                let Some(close) = block.find("*/") else {
                    return "";
                };
                match open {
                    Some(open) if open < close => {
                        depth += 1;
                        block = &block[open + 2..];
                    }
                    _ => {
                        depth -= 1;
                        block = &block[close + 2..];
                    }
                }
            }
            text = block;
        } else {
            return text;
        }
    }
}

/// Whether `text` holds a name some boundary call below is recognised by. A
/// file without one has no findings, so it needn't be parsed.
fn may_reach_boundary(text: &str) -> bool {
    text.contains("Command")
        || NETWORK_CONSTRUCTORS
            .iter()
            .any(|[owner, _]| text.contains(owner))
        || NATIVE_CALL_SEGMENTS
            .iter()
            .any(|segment| text.contains(segment))
}

/// Each file's context, and the syntax of the files that had to be parsed to
/// find their child modules.
type ModuleTree = (
    BTreeMap<PathBuf, ModuleContext>,
    BTreeMap<PathBuf, syn::File>,
);

fn module_contexts(member_root: &Path, classified_package: bool) -> Result<ModuleTree, String> {
    let src = member_root.join("src");
    let mut roots = vec![src.join("lib.rs"), src.join("main.rs")];
    roots.extend(rust_files(&src.join("bin"))?);
    let mut contexts = BTreeMap::new();
    let mut parsed = BTreeMap::new();
    let mut pending = roots
        .into_iter()
        .filter(|root| root.is_file())
        .map(|root| (root, ModuleContext::default(), true))
        .collect::<Vec<_>>();
    while let Some((file, context, directory_owner)) = pending.pop() {
        if contexts.contains_key(&file) {
            continue;
        }
        contexts.insert(file.clone(), context);
        let text = read_rust_file(&file)?;
        if !may_declare_file_module(&text) {
            continue;
        }
        let syntax = parse_rust_text(&file, &text)?;
        let directory = file.parent().unwrap_or(member_root).to_path_buf();
        let owner = directory_owner
            || file
                .file_name()
                .is_some_and(|name| name == "mod.rs" || name == "lib.rs" || name == "main.rs");
        for item in &syntax.items {
            let syn::Item::Mod(module) = item else {
                continue;
            };
            if module.content.is_some() {
                continue;
            }
            let child = ModuleContext {
                test: context.test || has_test_cfg(&module.attrs) || module.ident == "tests",
                exempt: context.exempt
                    || (classified_package && has_exact_classified_full_tests_cfg(&module.attrs)),
            };
            let name = module.ident.to_string();
            let candidates = if let Some(path) = path_attribute(&module.attrs) {
                vec![directory.join(path)]
            } else {
                let base = if owner {
                    directory.clone()
                } else {
                    directory.join(file.file_stem().unwrap_or_default())
                };
                vec![
                    base.join(format!("{name}.rs")),
                    base.join(&name).join("mod.rs"),
                ]
            };
            if let Some(target) = candidates.into_iter().find(|candidate| candidate.is_file()) {
                let target_owner = target.file_name().is_some_and(|name| name == "mod.rs");
                pending.push((target, child, target_owner));
            }
        }
        parsed.insert(file, syntax);
    }
    Ok((contexts, parsed))
}

fn path_attribute(attrs: &[syn::Attribute]) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if !attr.path().is_ident("path") {
            return None;
        }
        let syn::Meta::NameValue(value) = &attr.meta else {
            return None;
        };
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(path),
            ..
        }) = &value.value
        else {
            return None;
        };
        Some(path.value())
    })
}

/// Boundary findings as validation errors.
pub fn boundary_errors(findings: &BTreeSet<String>) -> Vec<String> {
    findings
        .iter()
        .map(|finding| format!("routine unit harness reaches a hard boundary: {finding}"))
        .collect()
}

pub fn validate_boundary(repo: &Path) -> Result<(), Vec<String>> {
    match scan_routine_boundaries(repo) {
        Ok(findings) if findings.is_empty() => Ok(()),
        Ok(findings) => Err(boundary_errors(&findings)),
        Err(error) => Err(vec![error]),
    }
}

fn rust_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut pending = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)
            .map_err(|error| format!("read {}: {error}", directory.display()))?
        {
            let path = entry
                .map_err(|error| format!("read {} entry: {error}", directory.display()))?
                .path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().and_then(|value| value.to_str()) == Some("rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

struct RiskVisitor<'a> {
    package: &'a str,
    relative: &'a str,
    classified_package: bool,
    test_scope: bool,
    module_path: Vec<String>,
    process_command_aliases: Vec<BTreeSet<String>>,
    findings: &'a mut BTreeSet<String>,
}

impl RiskVisitor<'_> {
    fn inspect(&mut self, name: &str, block: &syn::Block) {
        let scope = if self.module_path.is_empty() {
            name.to_owned()
        } else {
            format!("{}::{name}", self.module_path.join("::"))
        };
        let calls = inspect_calls(block, &self.process_command_aliases);
        for (category, found) in [
            ("network", calls.reaches_network),
            ("process", calls.launches_process),
            ("native", calls.reaches_native),
        ] {
            if found {
                self.findings.insert(format!(
                    "{}::{}::{}::{}",
                    self.package, self.relative, scope, category
                ));
            }
        }
    }
}

impl<'ast> Visit<'ast> for RiskVisitor<'_> {
    fn visit_file(&mut self, node: &'ast syn::File) {
        collect_item_process_aliases(
            &node.items,
            self.process_command_aliases
                .last_mut()
                .expect("root process command alias scope"),
        );
        visit::visit_file(self, node);
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if self.classified_package && has_exact_classified_full_tests_cfg(&node.attrs) {
            return;
        }
        let prior = self.test_scope;
        self.test_scope = prior || has_test_cfg(&node.attrs) || node.ident == "tests";
        self.module_path.push(node.ident.to_string());
        let parent_aliases = self
            .process_command_aliases
            .last()
            .expect("parent process command alias scope")
            .clone();
        let mut aliases = BTreeSet::new();
        if let Some((_, items)) = &node.content {
            collect_item_process_aliases(items, &mut aliases);
            collect_parent_process_aliases(items, &parent_aliases, &mut aliases);
        }
        self.process_command_aliases.push(aliases);
        visit::visit_item_mod(self, node);
        self.process_command_aliases.pop();
        self.module_path.pop();
        self.test_scope = prior;
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if self.classified_package && has_exact_classified_full_tests_cfg(&node.attrs) {
            return;
        }
        let is_test = self.test_scope || has_test_attr(&node.attrs) || has_test_cfg(&node.attrs);
        if is_test {
            self.inspect(&node.sig.ident.to_string(), &node.block);
        }
        let prior = self.test_scope;
        self.test_scope = is_test;
        visit::visit_item_fn(self, node);
        self.test_scope = prior;
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        if self.classified_package && has_exact_classified_full_tests_cfg(&node.attrs) {
            return;
        }
        let prior = self.test_scope;
        self.test_scope = prior || has_test_cfg(&node.attrs);
        visit::visit_item_impl(self, node);
        self.test_scope = prior;
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        if self.test_scope || has_test_attr(&node.attrs) {
            self.inspect(&node.sig.ident.to_string(), &node.block);
        }
        visit::visit_impl_item_fn(self, node);
    }
}

#[derive(Default)]
struct CallRisks {
    reaches_network: bool,
    launches_process: bool,
    reaches_native: bool,
}

fn inspect_calls(block: &syn::Block, module_aliases: &[BTreeSet<String>]) -> CallRisks {
    let mut visitor = CallRiskVisitor {
        module_aliases,
        block_aliases: Vec::new(),
        risks: CallRisks::default(),
    };
    visitor.visit_block(block);
    visitor.risks
}

struct CallRiskVisitor<'a> {
    module_aliases: &'a [BTreeSet<String>],
    block_aliases: Vec<BTreeSet<String>>,
    risks: CallRisks,
}

impl<'ast> Visit<'ast> for CallRiskVisitor<'_> {
    fn visit_block(&mut self, node: &'ast syn::Block) {
        let mut aliases = self.block_aliases.last().cloned().unwrap_or_else(|| {
            self.module_aliases
                .last()
                .expect("function module alias scope")
                .clone()
        });
        collect_block_process_aliases(node, &mut aliases);
        self.block_aliases.push(aliases);
        visit::visit_block(self, node);
        self.block_aliases.pop();
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(function) = node.func.as_ref() {
            let segments = function
                .path
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect::<Vec<_>>();
            let launches_process = is_process_constructor(
                &segments,
                self.block_aliases.last().expect("call block alias scope"),
                self.module_aliases,
            );
            self.risks.launches_process |= launches_process;
            self.risks.reaches_network |= is_network_constructor(&segments);
            self.risks.reaches_native |= segments
                .iter()
                .any(|segment| is_native_call_segment(segment));
            if launches_process {
                self.risks.reaches_native |= node
                    .args
                    .first()
                    .and_then(static_string)
                    .is_some_and(|program| is_native_executable(&program));
            }
        }
        visit::visit_expr_call(self, node);
    }
}

fn static_string(expression: &syn::Expr) -> Option<String> {
    if let syn::Expr::Lit(syn::ExprLit {
        lit: syn::Lit::Str(value),
        ..
    }) = expression
    {
        Some(value.value())
    } else {
        None
    }
}

const NATIVE_CALL_SEGMENTS: &[&str] = &[
    "ffmpeg",
    "ffmpeg_next",
    "libloading",
    "pdfium",
    "onnx",
    "vulkan",
    "maturin",
];

const NETWORK_CONSTRUCTORS: &[[&str; 2]] = &[
    ["TcpListener", "bind"],
    ["TcpStream", "connect"],
    ["TcpStream", "connect_timeout"],
    ["UdpSocket", "connect"],
    ["UdpSocket", "bind"],
    ["UnixListener", "bind"],
    ["UnixStream", "connect"],
    ["UnixDatagram", "bind"],
    ["Socket", "new"],
];

fn is_native_call_segment(segment: &str) -> bool {
    NATIVE_CALL_SEGMENTS.contains(&segment)
}

fn is_native_executable(program: &str) -> bool {
    program
        .rsplit(['/', '\\'])
        .next()
        .is_some_and(|name| matches!(name, "ffmpeg" | "maturin"))
}

fn is_network_constructor(segments: &[String]) -> bool {
    NETWORK_CONSTRUCTORS
        .iter()
        .any(|suffix| path_ends_with(segments, suffix))
}

fn is_process_constructor(
    segments: &[String],
    local_aliases: &BTreeSet<String>,
    module_aliases: &[BTreeSet<String>],
) -> bool {
    if segments.last().map(String::as_str) != Some("new") {
        return false;
    }
    let direct = path_ends_with(segments, &["process", "Command", "new"]);
    if direct {
        return true;
    }
    let Some((alias, qualifiers)) = segments[..segments.len() - 1].split_last() else {
        return false;
    };
    if qualifiers.is_empty() {
        return local_aliases.contains(alias);
    }
    let target_scope = if qualifiers == ["self"] {
        module_aliases.last()
    } else if qualifiers == ["crate"] {
        module_aliases.first()
    } else if qualifiers.iter().all(|segment| segment == "super")
        && qualifiers.len() < module_aliases.len()
    {
        module_aliases.get(module_aliases.len() - 1 - qualifiers.len())
    } else {
        None
    };
    target_scope.is_some_and(|aliases| aliases.contains(alias))
}

fn path_ends_with(segments: &[String], suffix: &[&str]) -> bool {
    segments.len() >= suffix.len()
        && segments[segments.len() - suffix.len()..]
            .iter()
            .map(String::as_str)
            .eq(suffix.iter().copied())
}

fn collect_item_process_aliases(items: &[syn::Item], aliases: &mut BTreeSet<String>) {
    for item in items {
        if let syn::Item::Use(item_use) = item {
            collect_process_aliases(&item_use.tree, &mut Vec::new(), aliases);
        }
    }
}

fn collect_block_process_aliases(block: &syn::Block, aliases: &mut BTreeSet<String>) {
    for statement in &block.stmts {
        if let syn::Stmt::Item(syn::Item::Use(item_use)) = statement {
            collect_process_aliases(&item_use.tree, &mut Vec::new(), aliases);
        }
    }
}

fn collect_parent_process_aliases(
    items: &[syn::Item],
    parent_aliases: &BTreeSet<String>,
    aliases: &mut BTreeSet<String>,
) {
    for item in items {
        if let syn::Item::Use(item_use) = item {
            collect_relative_process_aliases(
                &item_use.tree,
                &mut Vec::new(),
                parent_aliases,
                aliases,
            );
        }
    }
}

fn collect_relative_process_aliases(
    tree: &syn::UseTree,
    prefix: &mut Vec<String>,
    parent_aliases: &BTreeSet<String>,
    aliases: &mut BTreeSet<String>,
) {
    match tree {
        syn::UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            collect_relative_process_aliases(&path.tree, prefix, parent_aliases, aliases);
            prefix.pop();
        }
        syn::UseTree::Name(name) => {
            let name = name.ident.to_string();
            if prefix.as_slice() == ["super"] && parent_aliases.contains(&name) {
                aliases.insert(name);
            }
        }
        syn::UseTree::Rename(rename) => {
            if prefix.as_slice() == ["super"] && parent_aliases.contains(&rename.ident.to_string())
            {
                aliases.insert(rename.rename.to_string());
            }
        }
        syn::UseTree::Group(group) => {
            for item in &group.items {
                collect_relative_process_aliases(item, prefix, parent_aliases, aliases);
            }
        }
        syn::UseTree::Glob(_) => {
            if prefix.as_slice() == ["super"] {
                aliases.extend(parent_aliases.iter().cloned());
            }
        }
    }
}

fn collect_process_aliases(
    tree: &syn::UseTree,
    prefix: &mut Vec<String>,
    aliases: &mut BTreeSet<String>,
) {
    match tree {
        syn::UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            collect_process_aliases(&path.tree, prefix, aliases);
            prefix.pop();
        }
        syn::UseTree::Name(name) => {
            if is_process_command_path(prefix, &name.ident.to_string()) {
                aliases.insert(name.ident.to_string());
            }
        }
        syn::UseTree::Rename(rename) => {
            if is_process_command_path(prefix, &rename.ident.to_string()) {
                aliases.insert(rename.rename.to_string());
            }
        }
        syn::UseTree::Group(group) => {
            for item in &group.items {
                collect_process_aliases(item, prefix, aliases);
            }
        }
        syn::UseTree::Glob(_) => {}
    }
}

fn is_process_command_path(prefix: &[String], name: &str) -> bool {
    name == "Command"
        && (path_ends_with(prefix, &["std", "process"])
            || path_ends_with(prefix, &["tokio", "process"]))
}

fn has_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let path = attr.path();
        path.is_ident("test")
            || path.segments.last().is_some_and(|segment| {
                matches!(
                    segment.ident.to_string().as_str(),
                    "test" | "rstest" | "tokio_test"
                )
            })
    })
}

fn has_test_cfg(attrs: &[syn::Attribute]) -> bool {
    fn names_test(tokens: proc_macro2::TokenStream) -> bool {
        tokens.into_iter().any(|token| match token {
            proc_macro2::TokenTree::Ident(ident) => ident == "test",
            proc_macro2::TokenTree::Group(group) => names_test(group.stream()),
            _ => false,
        })
    }
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && matches!(&attr.meta, syn::Meta::List(list) if names_test(list.tokens.clone()))
    })
}

fn has_exact_classified_full_tests_cfg(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .meta
                .to_token_stream()
                .to_string()
                .split_whitespace()
                .collect::<String>()
                == "cfg(all(test,feature=\"full-tests\"))"
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn fixture() -> (TempDir, Registry) {
        let temp = TempDir::new().expect("tempdir");
        fs::create_dir_all(temp.path().join("core/crates/a/tests")).expect("test dir");
        fs::create_dir_all(temp.path().join("core/crates/a/src")).expect("src dir");
        fs::write(
            temp.path().join("core/Cargo.toml"),
            "[workspace]\nmembers = [\"crates/a\"]\n",
        )
        .expect("workspace");
        fs::write(
            temp.path().join("Makefile"),
            "RUST_HOST_EXCLUDES := --exclude solstone-core-speakers-analyze --exclude solstone-core-speakers-onnx --exclude solstone-core-vad-analyze\n",
        )
        .expect("Makefile");
        fs::create_dir_all(temp.path().join("core/distribution")).expect("distribution dir");
        fs::write(
            temp.path().join(SHIPPED_FEATURES_FILE),
            "# Released journals.\nshipped-dev # on\n",
        )
        .expect("shipped features");
        fs::create_dir_all(temp.path().join("core/ci")).expect("registry dir");
        fs::write(
            temp.path().join("core/ci/suites.toml"),
            r#"version = 1
sets = ["component"]
areas = ["a"]
platforms = ["linux"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 30

[[package_suites]]
id = "package::a"
package = "a"
set = "component"
areas = ["a"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = ["full-tests"]
"#,
        )
        .expect("registry");
        fs::write(
            temp.path().join("core/crates/a/Cargo.toml"),
            "[package]\nname = \"a\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
        )
        .expect("manifest");
        fs::write(
            temp.path().join("core/crates/a/tests/api.rs"),
            "fn main() {}\n",
        )
        .expect("integration test");
        fs::write(
            temp.path().join("core/crates/a/src/lib.rs"),
            "#[cfg(test)] mod tests { #[test] fn pure() { assert_eq!(2 + 2, 4); } }\n",
        )
        .expect("lib");
        let registry = Registry {
            version: 1,
            sets: vec![
                "component".to_owned(),
                "differential".to_owned(),
                "race".to_owned(),
                "live".to_owned(),
            ],
            areas: vec!["a".to_owned()],
            platforms: vec!["linux".to_owned()],
            prerequisites: vec!["cargo-cache".to_owned()],
            serial_groups: vec!["local-services".to_owned()],
            runtimes: vec!["none".to_owned()],
            timeouts: BTreeMap::from([("quick".to_owned(), 30)]),
            suites: vec![Suite {
                id: "a::api".to_owned(),
                package: "a".to_owned(),
                target: "api".to_owned(),
                set: "component".to_owned(),
                areas: vec!["a".to_owned()],
                platforms: vec!["linux".to_owned()],
                prerequisites: vec!["cargo-cache".to_owned()],
                timeout: "quick".to_owned(),
                serial_group: None,
                default_full: true,
                required_features: Vec::new(),
                runtime: "none".to_owned(),
                test_threads: None,
                windows: None,
            }],
            package_suites: vec![PackageSuite {
                id: "package::a".to_owned(),
                package: "a".to_owned(),
                set: "component".to_owned(),
                areas: vec!["a".to_owned()],
                platforms: vec!["linux".to_owned()],
                prerequisites: vec!["cargo-cache".to_owned()],
                timeout: "quick".to_owned(),
                serial_group: None,
                default_full: false,
                runtime: "none".to_owned(),
                features: Vec::new(),
                test_threads: None,
            }],
            legs: Vec::new(),
        };
        (temp, registry)
    }

    #[test]
    fn full_suite_can_add_declared_test_features_without_hiding_the_target() {
        let (temp, mut registry) = fixture();
        fs::write(
            temp.path().join("core/crates/a/Cargo.toml"),
            r#"
[package]
name = "a"
version = "0.0.0"
[features]
host = []
test-hooks = []
other = []
[[test]]
name = "api"
required-features = ["host"]
"#,
        )
        .unwrap();
        let target = discover_integration_suites(temp.path())
            .unwrap()
            .pop()
            .unwrap();
        let declared = workspace_package_features(temp.path()).unwrap();
        let matches = |suite: &Suite| suite_features_match(suite, &target, declared.get("a"));
        let suite = &mut registry.suites[0];
        suite.required_features = vec!["test-hooks".into()];
        assert!(!matches(suite), "missing host");
        suite.required_features = vec!["host".into(), "other".into()];
        assert!(!matches(suite), "unrelated feature");
        suite.required_features = vec!["full-tests".into(), "host".into()];
        assert!(!matches(suite), "undeclared test feature");
        suite.required_features = vec!["host".into(), "test-hooks".into()];
        assert!(matches(suite));
        suite.default_full = false;
        assert!(!matches(suite));
        suite.default_full = true;
        suite.platforms.push("windows".into());
        assert!(!matches(suite));
        suite.required_features.pop();
        assert!(matches(suite));
    }

    #[test]
    fn a_package_gating_tests_behind_full_tests_must_have_a_suite_that_runs_them() {
        let (temp, mut registry) = fixture();
        fs::write(
            temp.path().join("core/crates/a/Cargo.toml"),
            "[package]\nname = \"a\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[features]\nfull-tests = []\n",
        )
        .expect("manifest with full-tests");
        let errors = validate_registry(temp.path(), &registry).expect_err("orphaned feature");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("gates tests behind full-tests"))
        );

        registry.package_suites[0].features = vec!["full-tests".to_owned()];
        let errors = validate_registry(temp.path(), &registry).expect_err("not default full");
        assert!(errors.iter().any(|error| error.contains("never run")));

        registry.package_suites[0].default_full = true;
        assert_eq!(validate_registry(temp.path(), &registry), Ok(()));

        registry.package_suites[0]
            .features
            .push("absent".to_owned());
        let errors = validate_registry(temp.path(), &registry).expect_err("undeclared feature");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("does not declare"))
        );
    }

    #[test]
    fn a_package_suite_must_turn_on_the_shipped_features_its_package_declares() {
        let (temp, mut registry) = fixture();
        fs::write(
            temp.path().join("core/crates/a/Cargo.toml"),
            "[package]\nname = \"a\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[features]\nfull-tests = []\nshipped-dev = []\nunshipped-dev = []\n",
        )
        .expect("manifest with a shipped feature");
        registry.package_suites[0].default_full = true;
        registry.package_suites[0].features = vec!["full-tests".to_owned()];
        let errors = validate_registry(temp.path(), &registry).expect_err("left out");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("package::a leaves out shipped-dev"));

        registry.package_suites[0]
            .features
            .push("shipped-dev".to_owned());
        assert_eq!(validate_registry(temp.path(), &registry), Ok(()));

        // No list means no answer, not "nothing ships".
        fs::write(temp.path().join(SHIPPED_FEATURES_FILE), "# none\n").expect("empty list");
        let errors = validate_registry(temp.path(), &registry).expect_err("empty list");
        assert!(errors[0].contains("lists no features"), "{errors:?}");
    }

    #[test]
    fn registry_matches_every_manifest_target_exactly_once() {
        let (temp, registry) = fixture();
        assert_eq!(validate_registry(temp.path(), &registry), Ok(()));
    }

    #[test]
    fn registry_rejects_missing_duplicate_stale_and_unknown_values() {
        let (temp, mut registry) = fixture();
        registry.suites[0].set = "mystery".to_owned();
        registry.suites.push(registry.suites[0].clone());
        registry.suites.push(Suite {
            id: "a::stale".to_owned(),
            target: "stale".to_owned(),
            ..registry.suites[0].clone()
        });
        let errors = validate_registry(temp.path(), &registry).expect_err("must reject mutation");
        let joined = errors.join("\n");
        assert!(joined.contains("unknown set"));
        assert!(joined.contains("registered more than once"));
        assert!(joined.contains("stale or unknown"));

        registry.suites.clear();
        let errors = validate_registry(temp.path(), &registry).expect_err("must reject missing");
        assert!(
            errors
                .join("\n")
                .contains("unregistered Cargo integration target")
        );
    }

    #[test]
    fn registry_accepts_test_threads_only_from_two_to_eight() {
        let (temp, mut registry) = fixture();
        for threads in [2, 8] {
            registry.suites[0].test_threads = Some(threads);
            validate_registry(temp.path(), &registry).expect("declared thread count");
        }
        for threads in [0, 1, 9] {
            registry.suites[0].test_threads = Some(threads);
            let errors = validate_registry(temp.path(), &registry).expect_err("out of range");
            assert!(
                errors
                    .join("\n")
                    .contains("test_threads must be between 2 and 8")
            );
        }
    }

    #[test]
    fn registry_gives_each_windows_acknowledgement_one_suite() {
        let (temp, mut registry) = fixture();
        fs::write(
            temp.path().join("core/crates/a/tests/second.rs"),
            "fn main() {}\n",
        )
        .expect("second integration test");
        fs::create_dir_all(temp.path().join("scripts")).expect("scripts dir");
        let gate = temp.path().join("scripts/win-ci.cmd");
        fs::write(&gate, "@echo off\r\necho JOURNAL_WIN_CI_HEAD=%HEAD%\r\n").expect("gate");
        registry.platforms.push("windows".to_owned());
        registry.suites[0].platforms.push("windows".to_owned());
        registry.suites[0].windows = Some(crate::windows_suite::WindowsPolicy {
            satisfaction: "cargo".to_owned(),
            opt_in: None,
            args: Vec::new(),
            markers: Vec::new(),
            marker_patterns: Vec::new(),
            body: false,
            tests: Vec::new(),
            unlaunched: Vec::new(),
            acknowledgement: Some("FIXTURE_RECEIPT=executed/pass".to_owned()),
        });
        registry.suites.push(Suite {
            id: "a::second".to_owned(),
            target: "second".to_owned(),
            ..registry.suites[0].clone()
        });
        let errors = validate_registry(temp.path(), &registry).expect_err("shared receipt");
        assert_eq!(
            errors,
            vec![
                "suite a::second: Windows acknowledgement FIXTURE_RECEIPT is already emitted by suite a::api"
                    .to_owned()
            ]
        );

        // The host check counts the key, so a different value still collides.
        registry.suites[1].windows.as_mut().unwrap().acknowledgement =
            Some("FIXTURE_RECEIPT=other".to_owned());
        assert!(validate_registry(temp.path(), &registry).is_err());

        registry.suites[1].windows = None;
        assert_eq!(validate_registry(temp.path(), &registry), Ok(()));

        // The gate script echoing a suite's key prints it a second time too.
        fs::write(&gate, "@echo off\r\necho FIXTURE_RECEIPT=executed/pass\r\n")
            .expect("echoing gate");
        assert_eq!(
            validate_registry(temp.path(), &registry),
            Err(vec![
                "scripts/win-ci.cmd echoes Windows acknowledgement FIXTURE_RECEIPT that suite a::api already emits"
                    .to_owned()
            ])
        );
    }

    #[test]
    fn registry_enforces_runtime_and_explicit_default_exclusions() {
        let (temp, mut registry) = fixture();
        registry.suites[0].runtime = "ambient".to_owned();
        registry.suites[0].set = "race".to_owned();
        let errors = validate_registry(temp.path(), &registry).expect_err("must reject mutation");
        let joined = errors.join("\n");
        assert!(joined.contains("unknown runtime ambient"));
        assert!(joined.contains("excluded set race cannot be default_full"));

        registry.suites[0].runtime = "none".to_owned();
        registry.suites[0].set = "live".to_owned();
        registry.suites[0].default_full = false;
        let errors = validate_registry(temp.path(), &registry).expect_err("live is operator-only");
        assert!(
            errors
                .join("\n")
                .contains("live validation is operator-only")
        );
    }

    #[test]
    fn routine_boundary_rejects_hard_boundaries_without_an_allowlist() {
        let (temp, _registry) = fixture();
        fs::write(
            temp.path().join("core/crates/a/src/lib.rs"),
            r#"use std::process::Command;
            #[cfg(test)] mod tests {
                enum Command { Version }
                struct DomainCommand;
                impl DomainCommand { fn new() -> Self { Self } }
                struct NativePlan { vulkan_identity: &'static str }
                fn stage_onnx_fixture() {}
                fn temporary_path() { let _ = std::process::id(); }
                #[test] fn lexical_lookalikes_are_safe() {
                    let command = Command::Version;
                    let _domain = DomainCommand::new();
                    let spawner = "fake";
                    let sleepy = "fake";
                    let tool = "cargo";
                    let model = "model.onnx";
                    let plan = NativePlan { vulkan_identity: "vulkan" };
                    stage_onnx_fixture();
                    temporary_path();
                    assert!(matches!(command, Command::Version));
                    assert_eq!((spawner, sleepy, tool), ("fake", "fake", "cargo"));
                    assert_eq!((model, plan.vulkan_identity), ("model.onnx", "vulkan"));
                    let _clock = std::time::Instant::now();
                    let _lock = std::sync::Mutex::new(());
                    let _constructed_error = "ureq::Error::Timeout";
                }
                #[test] fn nested_process_alias_does_not_leak() {
                    {
                        use std::process::Command as Runner;
                        let _ = std::mem::size_of::<Runner>();
                    }
                    struct Runner;
                    impl Runner { fn new() -> Self { Self } }
                    let _domain = Runner::new();
                }
            }
"#,
        )
        .expect("safe domain command");
        assert_eq!(validate_boundary(temp.path()), Ok(()));
        fs::write(
            temp.path().join("core/crates/a/src/lib.rs"),
            r#"use std::process::Command as ParentRunner;
            #[cfg(test)] mod tests {
                use super::*;
                fn ffmpeg(_: &[&str]) {}

                use std::process::Command as Runner;
                use tokio::process::Command as AsyncRunner;

                #[test] fn launches_host_through_explicit_parent_glob() {
                    ParentRunner::new("cargo");
                }
                #[test] fn launches_host_through_qualified_parent() {
                    super::ParentRunner::new("cargo");
                }
                #[test] fn launches_host_through_qualified_crate_root() {
                    crate::ParentRunner::new("cargo");
                }
                #[test] fn launches_host_through_module_alias() {
                    Runner::new("cargo");
                }
                #[test] fn launches_host_through_qualified_self() {
                    self::Runner::new("cargo");
                }
                #[test] fn launches_host_through_local_alias() {
                    use std::process::Command as LocalRunner;
                    LocalRunner::new("cargo");
                }
                #[test] fn launches_host_through_grouped_alias() {
                    use std::process::{Command as GroupedRunner};
                    GroupedRunner::new("cargo");
                }
                #[test] fn launches_host_through_async_alias() {
                    AsyncRunner::new("cargo");
                }
                #[test] fn launches_host_through_direct_path() {
                    std::process::Command::new("cargo");
                }
                #[test] fn launches_native_executable() {
                    Runner::new("ffmpeg");
                }
                #[test] fn non_native_executable_with_native_strings() {
                    Runner::new("echo");
                    let _ = ("model.onnx", "vulkan", "pdfium");
                }
                #[test] fn calls_native_helper() {
                    ffmpeg(&[]);
                }
                #[test] fn calls_native_crate() {
                    ffmpeg_next::init();
                }
                #[test] fn calls_dynamic_loader() {
                    libloading::Library::new("libexample.so");
                }
                #[test] fn opens_network_socket() {
                    let _ = std::net::TcpListener::bind("127.0.0.1:0");
                }
                mod nested {
                    #[test] fn launches_host_through_two_parents() {
                        super::super::ParentRunner::new("cargo");
                    }
                }
            }
"#,
        )
        .expect("mutate lib");
        let errors = validate_boundary(temp.path()).expect_err("hard boundary must red");
        assert!(errors.iter().any(|error| error.contains("process")));
        assert!(errors.iter().any(|error| error.contains("native")));
        assert!(errors.iter().any(|error| error.contains("network")));

        let observed = scan_routine_boundaries(temp.path()).expect("scan risky forms");
        for expected in [
            "launches_host_through_explicit_parent_glob::process",
            "launches_host_through_qualified_parent::process",
            "launches_host_through_qualified_crate_root::process",
            "launches_host_through_module_alias::process",
            "launches_host_through_qualified_self::process",
            "launches_host_through_local_alias::process",
            "launches_host_through_grouped_alias::process",
            "launches_host_through_async_alias::process",
            "launches_host_through_direct_path::process",
            "launches_native_executable::process",
            "launches_native_executable::native",
            "non_native_executable_with_native_strings::process",
            "calls_native_helper::native",
            "calls_native_crate::native",
            "calls_dynamic_loader::native",
            "opens_network_socket::network",
            "nested::launches_host_through_two_parents::process",
        ] {
            assert!(
                observed.iter().any(|finding| finding.ends_with(expected)),
                "missing scanner control {expected}"
            );
        }
        assert!(
            !observed
                .iter()
                .any(|finding| finding
                    .ends_with("non_native_executable_with_native_strings::native")),
            "native words outside call/executable position are not runtime evidence"
        );

        fs::write(
            temp.path().join("core/crates/a/src/lib.rs"),
            "#[cfg(test)] mod tests { #[test] fn pure_again() {} }\n",
        )
        .expect("shrink lib");
        assert_eq!(validate_boundary(temp.path()), Ok(()));
    }

    #[test]
    fn routine_boundary_follows_module_declarations_and_path_attributes() {
        let (temp, _registry) = fixture();
        let crate_root = temp.path().join("core/crates/a");
        let src = crate_root.join("src");
        fs::write(
            src.join("lib.rs"),
            "#[cfg(test)]\nmod helpers;\n#[cfg(test)]\n#[path = \"../shared/probe.rs\"]\nmod probe;\n",
        )
        .expect("lib");
        fs::write(
            src.join("helpers.rs"),
            "use std::process;\npub fn spawn() { process::Command::new(\"git\"); }\n",
        )
        .expect("test-only helper file");
        fs::create_dir_all(crate_root.join("shared")).expect("shared dir");
        fs::write(
            crate_root.join("shared/probe.rs"),
            "pub fn open() { let _ = std::net::TcpStream::connect(\"127.0.0.1:1\"); }\n",
        )
        .expect("path file outside src");
        let findings = scan_routine_boundaries(temp.path()).expect("scan");
        assert!(
            findings
                .iter()
                .any(|finding| finding.contains("helpers.rs::spawn::process")),
            "{findings:?}"
        );
        assert!(
            findings
                .iter()
                .any(|finding| finding.contains("shared/probe.rs::open::network")),
            "{findings:?}"
        );

        fs::write(
            src.join("lib.rs"),
            "#[cfg(feature = \"full-tests\")]\nimpl Probe { fn open() { std::net::TcpStream::connect(\"127.0.0.1:1\"); } }\nstruct Probe;\n",
        )
        .expect("feature-only production impl");
        assert_eq!(
            scan_routine_boundaries(temp.path()).expect("scan"),
            BTreeSet::new(),
            "a full-tests feature cfg is not a test cfg"
        );
    }

    #[test]
    fn text_filters_keep_every_file_that_could_declare_a_module_or_reach_a_boundary() {
        for declares in [
            "mod a;",
            "pub(crate) mod a ;",
            "#[cfg(test)]\n#[path = \"x.rs\"]\nmod r#loop;",
            "mod /* { } */ b // c {\n;",
            "mod\tc/* /* nested */ */;",
            "mod inner { mod deep; }",
        ] {
            assert!(may_declare_file_module(declares), "{declares}");
        }
        for not_declares in ["mod tests { }", "model;", "a_mod b;", "fn mod_x();", ""] {
            assert!(!may_declare_file_module(not_declares), "{not_declares}");
        }
        for reaches in ["Command", "UdpSocket", "libloading", "onnx"] {
            assert!(may_reach_boundary(reaches), "{reaches}");
        }
        assert!(!may_reach_boundary("fn pure() { let _ = 2 + 2; }"));
    }

    #[test]
    fn routine_boundary_exempts_only_exact_classified_scope_in_authorized_packages() {
        let (temp, _registry) = fixture();
        let src = temp.path().join("core/crates/a/src");
        fs::write(
            src.join("lib.rs"),
            r#"#[cfg(all(test, feature = "full-tests"))]
            mod broad_tests {
                #[test] fn launches_process() { std::process::Command::new("cargo"); }
            }
            #[cfg(all(test, not(feature = "full-tests")))]
            mod routine_tests { #[test] fn pure() { assert_eq!(2 + 2, 4); } }
"#,
        )
        .expect("classified inline module");
        fs::write(
            src.join("external_tests.rs"),
            r#"#![cfg(all(test, feature = "full-tests"))]
            #[test] fn opens_socket() { let _ = std::net::TcpListener::bind("127.0.0.1:0"); }
"#,
        )
        .expect("classified external file");
        assert_eq!(validate_boundary(temp.path()), Ok(()));

        fs::write(
            src.join("external_tests.rs"),
            r#"#[test] fn opens_socket() { let _ = std::net::TcpListener::bind("127.0.0.1:0"); }
"#,
        )
        .expect("remove external file cfg");
        let errors = validate_boundary(temp.path()).expect_err("missing inner cfg must red");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("external_tests.rs"))
        );
        fs::write(src.join("external_tests.rs"), "#[test] fn pure() {}\n")
            .expect("restore pure external file");

        fs::write(
            src.join("lib.rs"),
            r#"#[cfg(all(test, feature = "full-tests", feature = "host"))]
            mod broad_tests {
                #[test] fn launches_process() { std::process::Command::new("cargo"); }
            }
"#,
        )
        .expect("combine platform and classification cfg");
        assert!(
            validate_boundary(temp.path()).is_err(),
            "a combined lookalike cfg must not receive the exact exemption"
        );
        fs::write(
            src.join("lib.rs"),
            "#[cfg(test)] mod tests { #[test] fn pure() {} }\n",
        )
        .expect("restore authorized package to pure scope");

        fs::write(
            temp.path().join("core/Cargo.toml"),
            "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\n",
        )
        .expect("add fifth package");
        fs::create_dir_all(temp.path().join("core/crates/b/src")).expect("fifth package src");
        fs::write(
            temp.path().join("core/crates/b/Cargo.toml"),
            "[package]\nname = \"b\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
        )
        .expect("fifth package manifest");
        fs::write(
            temp.path().join("core/crates/b/src/lib.rs"),
            r#"#[cfg(all(test, feature = "full-tests"))]
            mod broad_tests {
                #[test] fn launches_process() { std::process::Command::new("cargo"); }
            }
"#,
        )
        .expect("fifth package lookalike");
        let errors = validate_boundary(temp.path()).expect_err("fifth package must red");
        assert!(errors.iter().any(|error| error.contains("b::")));
    }

    #[test]
    fn coverage_report_round_trips_through_the_runner_path() {
        let temp = TempDir::new().expect("tempdir");
        let path = temp.path().join("005-windows-crosscheck.coverage.json");
        let entries = vec![
            CoverageEntry {
                scope: "lib".to_owned(),
                declared: 128,
                excluded: 73,
                basis: "ring, libsqlite3-sys, ffmpeg-sys-next (native-msvc-build-oracle)"
                    .to_owned(),
            },
            CoverageEntry {
                scope: "tests".to_owned(),
                declared: 134,
                excluded: 79,
                basis: "ring, libsqlite3-sys, ffmpeg-sys-next (native-msvc-build-oracle)"
                    .to_owned(),
            },
        ];
        fs::write(
            &path,
            serde_json::to_vec_pretty(&entries).expect("serialize coverage"),
        )
        .expect("write coverage fixture");

        let read = read_coverage_report(&path).expect("coverage report parses");
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].scope, "lib");
        assert_eq!(read[0].declared, 128);
        assert_eq!(read[0].excluded, 73);
        assert_eq!(read[1].scope, "tests");
        assert_eq!(read[1].excluded, 79);
    }

    #[test]
    fn coverage_report_absent_or_invalid_reads_as_none_not_an_error() {
        let temp = TempDir::new().expect("tempdir");
        assert!(read_coverage_report(&temp.path().join("missing.json")).is_none());

        let garbage = temp.path().join("garbage.json");
        fs::write(&garbage, "not json").expect("write garbage fixture");
        assert!(read_coverage_report(&garbage).is_none());
    }

    #[test]
    fn write_coverage_report_is_a_noop_without_a_runner_path() {
        assert_eq!(write_coverage_report_to_path(None, &[]), Ok(()));
    }

    #[test]
    fn rustup_toolchain_parser_accepts_only_direct_toolchain_cargo_paths() {
        let direct = if cfg!(windows) {
            PathBuf::from(
                r"C:\Users\builder\.rustup\toolchains\1.97.1-x86_64-pc-windows-msvc\bin\cargo.exe",
            )
        } else {
            PathBuf::from(
                "/home/builder/.rustup/toolchains/1.97.1-x86_64-unknown-linux-gnu/bin/cargo",
            )
        };
        let (bin_dir, toolchain) =
            cargo_environment::rustup_toolchain_from_program(&direct).expect("direct toolchain");
        assert_eq!(bin_dir, direct.parent().expect("bin dir"));
        assert_eq!(
            toolchain,
            if cfg!(windows) {
                "1.97.1-x86_64-pc-windows-msvc"
            } else {
                "1.97.1-x86_64-unknown-linux-gnu"
            }
        );

        let rejected = if cfg!(windows) {
            vec![
                PathBuf::from(r"C:\Users\builder\.cargo\bin\cargo.exe"),
                PathBuf::from("cargo"),
                PathBuf::from(r"toolchains\1.97.1-x86_64-pc-windows-msvc\bin\cargo.exe"),
                PathBuf::from(
                    r"C:\Users\builder\.rustup\toolchains\1.97.1-x86_64-pc-windows-msvc\bin\rustc.exe",
                ),
                PathBuf::from(
                    r"C:\Users\builder\.rustup\toolchains\1.97.1-x86_64-pc-windows-msvc\libexec\cargo.exe",
                ),
                PathBuf::from(
                    r"C:\Users\builder\.rustup\other\1.97.1-x86_64-pc-windows-msvc\bin\cargo.exe",
                ),
                PathBuf::from(r"C:\toolchains\bin\cargo.exe"),
            ]
        } else {
            vec![
                PathBuf::from("/home/builder/.cargo/bin/cargo"),
                PathBuf::from("cargo"),
                PathBuf::from("toolchains/1.97.1-x86_64-unknown-linux-gnu/bin/cargo"),
                PathBuf::from(
                    "/home/builder/.rustup/toolchains/1.97.1-x86_64-unknown-linux-gnu/bin/rustc",
                ),
                PathBuf::from(
                    "/home/builder/.rustup/toolchains/1.97.1-x86_64-unknown-linux-gnu/libexec/cargo",
                ),
                PathBuf::from(
                    "/home/builder/.rustup/other/1.97.1-x86_64-unknown-linux-gnu/bin/cargo",
                ),
                PathBuf::from("/toolchains/bin/cargo"),
            ]
        };
        for path in rejected {
            assert_eq!(
                cargo_environment::rustup_toolchain_from_program(&path),
                None,
                "expected rejection for {}",
                path.display()
            );
        }
    }

    #[test]
    fn prepend_path_dir_handles_unset_empty_leading_and_non_leading_entries() {
        let bin = if cfg!(windows) {
            PathBuf::from(r"C:\Users\builder\.rustup\toolchains\1.97.1\bin")
        } else {
            PathBuf::from("/opt/rustup/toolchains/1.97.1/bin")
        };
        let other = if cfg!(windows) {
            PathBuf::from(r"C:\Users\builder\.cargo\bin")
        } else {
            PathBuf::from("/home/builder/.cargo/bin")
        };

        assert_eq!(
            cargo_environment::prepend_path_dir(None, &bin).expect("join none"),
            Some(bin.as_os_str().to_os_string())
        );
        let from_empty = cargo_environment::prepend_path_dir(Some(std::ffi::OsStr::new("")), &bin)
            .expect("join empty")
            .expect("returns bare bin");
        assert_eq!(from_empty, bin.as_os_str());
        assert_eq!(
            std::env::split_paths(&from_empty).collect::<Vec<_>>(),
            vec![bin.clone()]
        );

        let bin_with_slash = if cfg!(windows) {
            PathBuf::from(r"c:\users\builder\.rustup\toolchains\1.97.1\bin\")
        } else {
            PathBuf::from("/opt/rustup/toolchains/1.97.1/bin/")
        };
        let already_first = std::env::join_paths([&bin_with_slash, &other]).expect("join first");
        assert_eq!(
            cargo_environment::prepend_path_dir(Some(already_first.as_os_str()), &bin)
                .expect("check first"),
            None
        );

        let second = std::env::join_paths([&other, &bin]).expect("join second");
        let prepended = cargo_environment::prepend_path_dir(Some(second.as_os_str()), &bin)
            .expect("prepend second")
            .expect("prepends ahead of earlier entry");
        assert_eq!(
            std::env::split_paths(&prepended).collect::<Vec<_>>(),
            vec![
                bin,
                other.clone(),
                PathBuf::from(if cfg!(windows) {
                    r"C:\Users\builder\.rustup\toolchains\1.97.1\bin"
                } else {
                    "/opt/rustup/toolchains/1.97.1/bin"
                })
            ]
        );
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod cargo_env_full_tests {
    use super::*;

    #[test]
    fn apply_rustup_toolchain_pin_covers_positive_and_negative_branches() {
        let program = if cfg!(windows) {
            PathBuf::from(
                r"C:\Users\builder\.rustup\toolchains\1.97.1-x86_64-pc-windows-msvc\bin\cargo.exe",
            )
        } else {
            PathBuf::from("/opt/rustup/toolchains/1.97.1-x86_64-unknown-linux-gnu/bin/cargo")
        };
        let expected_tc = if cfg!(windows) {
            "1.97.1-x86_64-pc-windows-msvc"
        } else {
            "1.97.1-x86_64-unknown-linux-gnu"
        };
        let bin = program.parent().expect("bin dir").to_path_buf();
        let shim_dir = if cfg!(windows) {
            PathBuf::from(r"C:\Users\builder\.cargo\bin")
        } else {
            PathBuf::from("/home/builder/.cargo/bin")
        };
        let base_path = std::env::join_paths([&shim_dir]).expect("base path");

        // Positive: unset and empty RUSTUP_TOOLCHAIN with sibling rustc present.
        for current_tc in [None, Some(std::ffi::OsStr::new(""))] {
            let mut cmd = std::process::Command::new(&program);
            cargo_environment::apply_rustup_toolchain_pin(
                &mut cmd,
                &program,
                current_tc,
                Some(base_path.as_os_str()),
                |dir| dir == bin,
            );
            let envs: BTreeMap<_, _> = cmd
                .get_envs()
                .map(|(k, v)| (k.to_os_string(), v.map(std::ffi::OsStr::to_os_string)))
                .collect();
            assert_eq!(
                envs.get(std::ffi::OsStr::new("RUSTUP_TOOLCHAIN")),
                Some(&Some(std::ffi::OsString::from(expected_tc)))
            );
            let path_val = envs
                .get(std::ffi::OsStr::new("PATH"))
                .and_then(|v| v.as_ref())
                .expect("PATH prepended");
            assert_eq!(
                std::env::split_paths(path_val).collect::<Vec<_>>(),
                vec![bin.clone(), shim_dir.clone()]
            );
            assert!(!envs.contains_key(std::ffi::OsStr::new("RUSTC")));
        }

        // Negative twin 1: sibling rustc missing on disk.
        let mut missing_rustc = std::process::Command::new(&program);
        cargo_environment::apply_rustup_toolchain_pin(
            &mut missing_rustc,
            &program,
            None,
            Some(base_path.as_os_str()),
            |_| false,
        );
        assert_eq!(missing_rustc.get_envs().count(), 0);

        // Negative twin 2: caller supplied non-empty RUSTUP_TOOLCHAIN.
        let mut caller_pinned = std::process::Command::new(&program);
        cargo_environment::apply_rustup_toolchain_pin(
            &mut caller_pinned,
            &program,
            Some(std::ffi::OsStr::new("stable")),
            Some(base_path.as_os_str()),
            |_| true,
        );
        assert_eq!(caller_pinned.get_envs().count(), 0);
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/local_ipc.rs"]
mod local_ipc;
