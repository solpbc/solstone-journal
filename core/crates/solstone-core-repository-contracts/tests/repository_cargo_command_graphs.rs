// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

const CLIENT: &str = "solstone-core-retention-client";
const HOME: &str = "solstone-core-home-web";
const JOURNAL_IO: &str = "solstone-core-journal-io";
const RETENTION: &str = "solstone-core-retention";
const ALLOWED_DEPENDENTS: &[&str] = &["solstone-core-home-web"];

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("core crate has repository parent")
        .to_path_buf()
}

fn metadata(root: &Path) -> Value {
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--manifest-path",
            "core/Cargo.toml",
            "--locked",
            "--format-version",
            "1",
            "--no-deps",
        ])
        .current_dir(root)
        .output()
        .expect("locked workspace cargo metadata runs");
    assert!(
        output.status.success(),
        "locked workspace cargo metadata must succeed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("workspace cargo metadata parses")
}

#[test]
fn journal_io_deny_wrappers_exactly_match_declared_workspace_parents() {
    let root = repository_root();
    let metadata = metadata(&root);
    let workspace_members = metadata["workspace_members"]
        .as_array()
        .expect("workspace_members array")
        .iter()
        .map(|member| member.as_str().expect("workspace member id"))
        .collect::<BTreeSet<_>>();
    assert!(!workspace_members.is_empty(), "workspace must have members");
    let declared = metadata["packages"]
        .as_array()
        .expect("packages array")
        .iter()
        .filter(|package| {
            workspace_members.contains(package["id"].as_str().expect("package id"))
                && package["dependencies"]
                    .as_array()
                    .expect("package dependencies array")
                    .iter()
                    .any(|dependency| dependency["name"] == JOURNAL_IO)
        })
        .map(|package| package["name"].as_str().expect("package name").to_owned())
        .collect::<BTreeSet<_>>();

    let deny = fs::read_to_string(root.join("core/deny.toml")).expect("core deny policy reads");
    let marker = format!("{{ name = \"{JOURNAL_IO}\", wrappers = [");
    assert_eq!(
        deny.matches(&marker).count(),
        1,
        "deny policy must contain exactly one journal-io wrapper entry"
    );
    let tail = deny
        .split_once(&marker)
        .map(|(_, tail)| tail)
        .expect("journal-io wrapper entry starts");
    let wrapper_block = tail
        .split_once("], reason =")
        .map(|(wrappers, _)| wrappers)
        .expect("journal-io wrapper entry ends before its reason");
    let configured = wrapper_block
        .split('"')
        .filter(|field| *field == "solstone-core" || field.starts_with("solstone-core-"))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    assert!(
        !configured.is_empty(),
        "journal-io wrappers must not be empty"
    );

    let missing = declared
        .difference(&configured)
        .cloned()
        .collect::<Vec<_>>();
    let stale = configured
        .difference(&declared)
        .cloned()
        .collect::<Vec<_>>();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "journal-io wrappers must exactly match declared workspace parents\nmissing: {missing:?}\nstale: {stale:?}"
    );
}

#[test]
fn retention_client_has_no_unapproved_workspace_dependents() {
    let root = repository_root();
    let metadata = metadata(&root);
    let workspace_members = metadata["workspace_members"]
        .as_array()
        .expect("workspace_members array")
        .iter()
        .map(|member| member.as_str().expect("workspace member id"))
        .collect::<BTreeSet<_>>();
    let dependents = metadata["packages"]
        .as_array()
        .expect("packages array")
        .iter()
        .filter(|package| {
            workspace_members.contains(package["id"].as_str().expect("package id"))
                && package["dependencies"]
                    .as_array()
                    .expect("package dependencies array")
                    .iter()
                    .any(|dependency| dependency["name"] == CLIENT)
        })
        .map(|package| package["name"].as_str().expect("package name").to_owned())
        .collect::<BTreeSet<_>>();
    let allowed = ALLOWED_DEPENDENTS
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        dependents, allowed,
        "retention client workspace dependents must exactly match its allowlist"
    );

    let tree = Command::new("cargo")
        .args([
            "tree",
            "--manifest-path",
            "core/Cargo.toml",
            "--locked",
            "-p",
            CLIENT,
            "--edges",
            "normal",
            "--prefix",
            "none",
        ])
        .current_dir(root)
        .output()
        .expect("locked workspace cargo tree runs");
    assert!(
        tree.status.success(),
        "locked workspace cargo tree must succeed: {}",
        String::from_utf8_lossy(&tree.stderr)
    );
}

#[test]
fn home_uses_the_bounded_client_and_owning_review_types() {
    let metadata = metadata(&repository_root());
    let home = metadata["packages"]
        .as_array()
        .expect("packages array")
        .iter()
        .find(|package| package["name"] == HOME)
        .expect("home package");
    let dependencies = home["dependencies"].as_array().expect("home dependencies");
    assert!(
        dependencies
            .iter()
            .any(|dependency| dependency["name"] == CLIENT),
        "home must use the bounded retention client"
    );
    assert!(
        dependencies
            .iter()
            .any(|dependency| dependency["name"] == RETENTION),
        "home must use retention's owning rendered-review types"
    );
}

#[test]
fn ac16_settings_adds_no_native_linkage() {
    let root = repository_root();
    let manifest = root.join("core/Cargo.toml");
    let tree = Command::new("cargo")
        .args([
            "tree",
            "--manifest-path",
            manifest.to_str().expect("manifest path is UTF-8"),
            "-p",
            "solstone-core",
            "-e",
            "normal",
            "--prefix",
            "none",
            "--locked",
        ])
        .current_dir(&root)
        .output()
        .expect("cargo tree runs");
    assert!(
        tree.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&tree.stderr)
    );
    let closure = String::from_utf8(tree.stdout)
        .expect("cargo tree output is UTF-8")
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .map(ToOwned::to_owned)
        .collect::<BTreeSet<_>>();
    let metadata = Command::new("cargo")
        .args([
            "metadata",
            "--manifest-path",
            manifest.to_str().expect("manifest path is UTF-8"),
            "--locked",
            "--format-version",
            "1",
        ])
        .current_dir(&root)
        .output()
        .expect("cargo metadata runs");
    assert!(
        metadata.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&metadata.stderr)
    );
    let metadata: Value = serde_json::from_slice(&metadata.stdout).expect("metadata JSON parses");
    let linked = metadata["packages"]
        .as_array()
        .expect("metadata packages")
        .iter()
        .filter_map(|package| {
            let name = package["name"].as_str()?;
            (closure.contains(name) && !package["links"].is_null()).then_some(name.to_owned())
        })
        // A dashboard asset list handed to the shell's build script: links no
        // library, and its build script may not ask the linker for one.
        .filter(|name| {
            let package = metadata["packages"]
                .as_array()
                .expect("metadata packages")
                .iter()
                .find(|package| package["name"] == name.as_str())
                .expect("linked package");
            let assets_only = package["links"]
                .as_str()
                .is_some_and(|links| links.starts_with("solstone_convey_assets_"));
            if assets_only {
                let manifest =
                    std::path::Path::new(package["manifest_path"].as_str().expect("manifest path"));
                let build = std::fs::read_to_string(manifest.with_file_name("build.rs"))
                    .expect("an asset-list crate has a build script");
                assert!(
                    !build.contains("rustc-link"),
                    "{name} hands over an asset list and links nothing"
                );
            }
            !assets_only
        })
        .collect::<BTreeSet<_>>();
    let expected = BTreeSet::from([
        "aws-lc-rs".to_owned(),
        "aws-lc-sys".to_owned(),
        "ffmpeg-sys-next".to_owned(),
        "libsqlite3-sys".to_owned(),
        "ring".to_owned(),
    ]);
    assert_eq!(linked, expected);
}

const BACKUP: &str = "solstone-core-backup";
const BACKUP_STAND_IN: &str = "test-support";

/// Tests can also send a request to a server of their own, through this crate's
/// feature of the same name.
const BACKUP_RUNTIME: &str = "solstone-core-backup-runtime";

/// Whether a resolved build turns on what tests put in place of an owner's
/// backup tool or backup service. Several packages at once resolve to every
/// feature any of them turns on.
fn resolves_the_backup_stand_in(
    manifest: &str,
    packages: &BTreeSet<String>,
    features: &str,
    edges: &str,
) -> [bool; 2] {
    let mut command = Command::new("cargo");
    command.args([
        "tree",
        "--manifest-path",
        manifest,
        "--locked",
        "--target",
        "all",
        "--prefix",
        "none",
        "--format",
        "{p}|{f}|",
        "--edges",
        edges,
    ]);
    for package in packages {
        command.args(["--package", package]);
    }
    if !features.is_empty() {
        command.args(["--features", features]);
    }
    let tree = command
        .current_dir(repository_root())
        .output()
        .expect("cargo tree runs");
    assert!(
        tree.status.success(),
        "cargo tree failed for {manifest}: {}",
        String::from_utf8_lossy(&tree.stderr)
    );
    let tree = String::from_utf8(tree.stdout).expect("cargo tree output is UTF-8");
    [BACKUP, BACKUP_RUNTIME].map(|package| {
        let turned_on = tree
            .lines()
            .filter(|line| line.split(' ').next() == Some(package))
            .map(|line| line.split('|').nth(1).expect("a list of features"))
            .collect::<BTreeSet<_>>();
        assert!(
            !turned_on.is_empty(),
            "{manifest} no longer builds {package}, so this looks at nothing"
        );
        turned_on
            .iter()
            .any(|features| features.split(',').any(|name| name == BACKUP_STAND_IN))
    })
}

/// Tests can put a script in place of the restic an owner's backup runs, and a
/// server of their own in place of its service. A build that ships must not be
/// able to.
#[test]
fn no_shipped_build_can_run_a_scripted_backup_tool() {
    let read = |path: &str| fs::read_to_string(repository_root().join(path)).expect(path);
    let inventory: toml_edit::DocumentMut = read("core/distribution/inventory.toml")
        .parse()
        .expect("inventory parses");
    let workspace = metadata(&repository_root())["packages"]
        .as_array()
        .expect("packages array")
        .iter()
        .filter_map(|package| package["name"].as_str().map(str::to_owned))
        .collect::<BTreeSet<_>>();
    let (programs, elsewhere) = inventory["entry"]
        .as_array_of_tables()
        .expect("inventory entries")
        .iter()
        .filter(|entry| entry.get("kind").and_then(toml_edit::Item::as_str) == Some("bin"))
        .filter_map(|entry| entry.get("package")?.as_str().map(str::to_owned))
        .partition::<BTreeSet<_>, _>(|package| workspace.contains(package));
    assert!(programs.contains("solstone-core"), "{programs:?}");
    // Built from its own manifest, without the backup crate.
    assert_eq!(
        elsewhere,
        BTreeSet::from(["solstone-screen-ocr-helper".to_owned()])
    );
    let features = read("core/distribution/shipped-core-features.txt")
        .lines()
        .filter_map(|line| line.split('#').next())
        .map(str::trim)
        .filter(|feature| !feature.is_empty())
        .map(|feature| format!("solstone-core/{feature}"))
        .collect::<Vec<_>>()
        .join(",");
    assert!(!features.is_empty());
    let shipped = "no-dev";
    assert_eq!(
        resolves_the_backup_stand_in("core/Cargo.toml", &programs, &features, shipped),
        [false; 2]
    );
    for manifest in [
        "tools/ios-runtime/native/Cargo.toml",
        "tools/android-runtime/native/Cargo.toml",
        "tools/mobile-serving/Cargo.toml",
    ] {
        assert_eq!(
            resolves_the_backup_stand_in(manifest, &BTreeSet::new(), "", shipped),
            [false; 2],
            "{manifest}"
        );
    }
    // The same question, asked of a build that does turn them on.
    assert_eq!(
        resolves_the_backup_stand_in(
            "core/Cargo.toml",
            &BTreeSet::from(["solstone-core-offload".to_owned()]),
            "",
            "normal,build,dev"
        ),
        [true; 2]
    );
}

/// Every way a manifest can turn on the feature outside a test. Giving the crate
/// another name counts as one, because the feature could then be turned on under
/// that name, from another manifest too.
fn turns_on_the_backup_stand_in(name: &str, manifest: &toml_edit::DocumentMut) -> Vec<String> {
    fn lists(item: Option<&toml_edit::Item>) -> bool {
        item.and_then(toml_edit::Item::as_array)
            .is_some_and(|features| {
                features
                    .iter()
                    .any(|feature| feature.as_str() == Some(BACKUP_STAND_IN))
            })
    }
    fn dependencies(place: &str, table: Option<&toml_edit::Item>, found: &mut Vec<String>) {
        let ships = !place.ends_with("dev-dependencies");
        let Some(table) = table.and_then(toml_edit::Item::as_table_like) else {
            return;
        };
        for (key, dependency) in table.iter() {
            let package = dependency
                .get("package")
                .and_then(toml_edit::Item::as_str)
                .unwrap_or(key);
            if package == BACKUP && (key != BACKUP || ships && lists(dependency.get("features"))) {
                found.push(format!("[{place}] {key}"));
            }
        }
    }
    let mut found = Vec::new();
    dependencies(
        "workspace.dependencies",
        manifest
            .get("workspace")
            .and_then(|workspace| workspace.get("dependencies")),
        &mut found,
    );
    let mut places = vec![(String::new(), manifest.as_item())];
    if let Some(targets) = manifest
        .get("target")
        .and_then(toml_edit::Item::as_table_like)
    {
        places.extend(
            targets
                .iter()
                .map(|(target, item)| (format!("target.{target}."), item)),
        );
    }
    for (prefix, item) in places {
        for kind in ["dependencies", "build-dependencies", "dev-dependencies"] {
            dependencies(&format!("{prefix}{kind}"), item.get(kind), &mut found);
        }
    }
    if let Some(features) = manifest
        .get("features")
        .and_then(toml_edit::Item::as_table_like)
    {
        for (feature, values) in features.iter() {
            for value in values.as_array().into_iter().flatten() {
                let Some(value) = value.as_str() else {
                    continue;
                };
                let elsewhere = value
                    .split_once('/')
                    .is_some_and(|(_, feature)| feature == BACKUP_STAND_IN)
                    && value.trim_start_matches("dep:").starts_with(BACKUP)
                    && matches!(value.as_bytes().get(BACKUP.len()), Some(b'/' | b'?'));
                if elsewhere || (name == BACKUP && value == BACKUP_STAND_IN) {
                    found.push(format!("[features] {feature} = {value:?}"));
                }
            }
        }
    }
    found
}

#[test]
fn only_dev_dependencies_turn_on_the_scripted_backup_tool() {
    let root = repository_root();
    let tracked = Command::new("git")
        .args(["ls-files", "-z", "--", "Cargo.toml", "*/Cargo.toml"])
        .current_dir(&root)
        .output()
        .expect("git lists the manifests");
    assert!(tracked.status.success());
    let mut read = 0usize;
    let mut found = Vec::new();
    for path in String::from_utf8(tracked.stdout)
        .expect("manifest paths are UTF-8")
        .split('\0')
        .filter(|path| !path.is_empty() && !path.starts_with("core/vendor/"))
    {
        let text = fs::read_to_string(root.join(path)).expect("manifest reads");
        let manifest: toml_edit::DocumentMut = text.parse().expect("manifest parses");
        let name = manifest
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(toml_edit::Item::as_str)
            .unwrap_or_default()
            .to_owned();
        read += 1;
        found.extend(
            turns_on_the_backup_stand_in(&name, &manifest)
                .into_iter()
                .map(|line| format!("{path}: {line}")),
        );
    }
    assert!(read > 100, "only {read} manifests were read");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn every_way_to_turn_on_the_scripted_backup_tool_is_seen() {
    let seen = |name: &str, text: &str| {
        turns_on_the_backup_stand_in(name, &text.parse().expect("manifest parses")).len()
    };
    for text in [
        "[dependencies]\nsolstone-core-backup = { path = \"x\", features = [\"test-support\"] }",
        "[dependencies.solstone-core-backup]\npath = \"x\"\nfeatures = [\"a\", \"test-support\"]",
        "[dependencies]\nother = { package = \"solstone-core-backup\", path = \"x\" }",
        "[dev-dependencies]\nother = { package = \"solstone-core-backup\", path = \"x\" }",
        "[workspace.dependencies]\nother = { package = \"solstone-core-backup\", path = \"x\" }",
        "[build-dependencies]\nsolstone-core-backup = { path = \"x\", features = [\"test-support\"] }",
        "[target.'cfg(unix)'.dependencies]\nsolstone-core-backup = { path = \"x\", features = [\"test-support\"] }",
        "[workspace.dependencies]\nsolstone-core-backup = { path = \"x\", features = [\"test-support\"] }",
        "[features]\nfull-tests = [\"solstone-core-backup/test-support\"]",
        "[features]\nfull-tests = [\"solstone-core-backup?/test-support\"]",
    ] {
        assert_eq!(seen("some-crate", text), 1, "{text}");
    }
    assert_eq!(seen(BACKUP, "[features]\ndefault = [\"test-support\"]"), 1);
    for text in [
        "[dev-dependencies]\nsolstone-core-backup = { path = \"x\", features = [\"test-support\"] }",
        "[target.'cfg(unix)'.dev-dependencies]\nsolstone-core-backup = { path = \"x\", features = [\"test-support\"] }",
        "[features]\ntest-support = []",
        "[features]\nfull-tests = [\"solstone-core-backup-runtime/test-support\"]",
        "[dependencies]\nsolstone-core-backup = { path = \"x\", features = [\"full-tests\"] }",
    ] {
        assert_eq!(seen("some-crate", text), 0, "{text}");
    }
}
