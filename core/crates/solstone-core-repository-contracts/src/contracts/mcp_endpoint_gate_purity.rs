// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Table};

const ENDPOINT_DEPENDENCY: &str = "dep:solstone-core-mcp-endpoint";
const PDS_FEATURE: &str = "journal-pds";
const ENDPOINT_FEATURE: &str = "journal-mcp-endpoint";

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("core crate has repository parent")
        .to_path_buf()
}

fn crate_manifests(root: &Path) -> Vec<PathBuf> {
    let crates = root.join("core/crates");
    let mut manifests: Vec<_> = fs::read_dir(crates)
        .expect("core crates directory reads")
        .map(|entry| entry.expect("crate directory entry reads"))
        .filter(|entry| {
            entry
                .file_type()
                .expect("crate directory entry type reads")
                .is_dir()
        })
        .map(|entry| entry.path().join("Cargo.toml"))
        .filter(|manifest| manifest.is_file())
        .collect();
    manifests.sort();
    manifests
}

fn collect_source_files(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("source directory reads") {
        let path = entry.expect("source entry reads").path();
        if path.is_dir() {
            collect_source_files(&path, files);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            files.push(path);
        }
    }
}

fn source_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for manifest in crate_manifests(root) {
        let source = manifest
            .parent()
            .expect("crate manifest has parent")
            .join("src");
        if source.is_dir() {
            collect_source_files(&source, &mut files);
        }
    }
    files.sort();
    files
}

fn count_occurrences(files: &[PathBuf], needle: &str) -> usize {
    files
        .iter()
        .map(|path| {
            fs::read_to_string(path)
                .expect("production source reads")
                .matches(needle)
                .count()
        })
        .sum()
}

fn feature_table(document: &DocumentMut) -> Option<&Table> {
    document.get("features").and_then(Item::as_table)
}

fn feature_members(table: &Table, feature: &str) -> Option<Vec<String>> {
    table.get(feature).and_then(Item::as_array).map(|array| {
        array
            .iter()
            .filter_map(|member| member.as_str().map(str::to_owned))
            .collect()
    })
}

fn feature_reference_violations(
    manifest: &Path,
    document: &DocumentMut,
    root_manifest: &Path,
) -> Vec<String> {
    let Some(features) = feature_table(document) else {
        return Vec::new();
    };
    let is_cli = root_manifest
        .parent()
        .and_then(Path::parent)
        .is_some_and(|dir| manifest == dir.join("solstone-core-journal-cli/Cargo.toml"));
    let is_shell = root_manifest
        .parent()
        .and_then(Path::parent)
        .is_some_and(|dir| manifest == dir.join("solstone-core-convey-shell/Cargo.toml"));
    let mut violations = Vec::new();
    for (feature, value) in features.iter() {
        let Some(members) = value.as_array() else {
            continue;
        };
        for member in members.iter().filter_map(toml_edit::Value::as_str) {
            let activated = member.rsplit('/').next().unwrap_or(member);
            // Only the opt-in desktop view forwards the identically named CLI gate.
            if is_shell
                && feature == PDS_FEATURE
                && member == "solstone-core-journal-cli/journal-pds"
            {
                continue;
            }
            if matches!(activated, ENDPOINT_FEATURE | PDS_FEATURE) {
                violations.push(format!(
                    "{} feature {feature:?} aggregates {activated}",
                    manifest.display()
                ));
            }
            if member.starts_with("solstone-core-mcp-endpoint/") {
                violations.push(format!(
                    "{} feature {feature:?} activates the endpoint by forwarding {member}",
                    manifest.display()
                ));
            }
            if member == ENDPOINT_DEPENDENCY
                && !(manifest == root_manifest && feature == ENDPOINT_FEATURE)
                && !(is_cli && feature == PDS_FEATURE)
            {
                violations.push(format!(
                    "{} feature {feature:?} activates {ENDPOINT_DEPENDENCY}",
                    manifest.display()
                ));
            }
        }
    }
    violations
}

#[test]
fn mcp_endpoint_gate_is_single_pure_default_off_config_surface() {
    let root = repository_root();
    let manifests = crate_manifests(&root);
    let expected_manifest = root.join("core/crates/solstone-core/Cargo.toml");
    let root_text = fs::read_to_string(&expected_manifest).expect("root manifest reads");
    let root_document = root_text
        .parse::<DocumentMut>()
        .expect("root manifest is valid TOML");
    let root_features = feature_table(&root_document).expect("root manifest has feature table");
    assert_eq!(
        feature_members(root_features, ENDPOINT_FEATURE),
        Some(vec![ENDPOINT_DEPENDENCY.to_owned()]),
        "the guarded root feature must activate only its optional dependency"
    );
    // Cargo's omitted default feature means an empty default set and is safe.
    assert!(
        !root_features.contains_key("default"),
        "an omitted default feature remains the pure default-off shape"
    );

    let cli = root.join("core/crates/solstone-core-journal-cli/Cargo.toml");
    for manifest in &manifests {
        let text = fs::read_to_string(manifest).expect("crate manifest reads");
        let document = text
            .parse::<DocumentMut>()
            .unwrap_or_else(|error| panic!("parse {}: {error}", manifest.display()));
        if manifest == &cli {
            let features = feature_table(&document).expect("CLI features");
            assert!(
                feature_members(features, PDS_FEATURE)
                    .is_some_and(|deps| deps.iter().any(|dep| dep == ENDPOINT_DEPENDENCY))
            );
            let dep = &document["target"][r#"cfg(not(target_os = "ios"))"#]["dependencies"]["solstone-core-mcp-endpoint"];
            assert_eq!(dep["optional"].as_bool(), Some(true));
        }
        assert!(
            feature_reference_violations(manifest, &document, &expected_manifest).is_empty(),
            "MCP endpoint must not be aggregated by another feature: {manifest:?}"
        );
    }

    let sources = source_files(&root);
    let expected_module = root.join("core/crates/solstone-core-journal-config/src/mcp_endpoint.rs");
    let endpoint_files: Vec<_> = sources
        .iter()
        .filter(|path| path.file_name().and_then(|name| name.to_str()) == Some("mcp_endpoint.rs"))
        .collect();
    assert_eq!(endpoint_files.len(), 1);
    assert_eq!(endpoint_files[0], &expected_module);

    let capability_function = ["fn mcp_", "endpoint_capability"].concat();
    assert_eq!(count_occurrences(&sources, &capability_function), 1);

    let config_lib = root.join("core/crates/solstone-core-journal-config/src/lib.rs");
    assert_eq!(
        fs::read_to_string(config_lib)
            .expect("journal config library reads")
            .matches("mcp_endpoint::")
            .count(),
        1
    );
}

#[test]
fn feature_scan_rejects_non_default_aggregates_and_handles_real_feature_tables() {
    let root = repository_root();
    let root_manifest = root.join("core/crates/solstone-core/Cargo.toml");
    let injected = "[features]\nfull = [\"journal-mcp-endpoint\"]\n";
    let document = injected
        .parse::<DocumentMut>()
        .expect("synthetic manifest parses");
    let violations =
        feature_reference_violations(Path::new("synthetic/Cargo.toml"), &document, &root_manifest);
    assert_eq!(violations.len(), 1);
    assert!(violations[0].contains("full"));

    for member in [
        "solstone-core-mcp-endpoint/tiles-dev",
        "journal-pds",
        "solstone-core-journal-cli/journal-pds",
        "solstone-core-journal-cli?/journal-pds",
        "dep:solstone-core-mcp-endpoint",
    ] {
        let synthetic = format!(
            r#"[features]
full = ["{member}"]"#
        )
        .parse::<DocumentMut>()
        .unwrap();
        assert_eq!(
            feature_reference_violations(
                Path::new("synthetic/Cargo.toml"),
                &synthetic,
                &root_manifest
            )
            .len(),
            1
        );
    }

    let weak = r#"[features]
full = ["solstone-core-mcp-endpoint?/tiles-dev"]"#
        .parse::<DocumentMut>()
        .unwrap();
    assert!(
        feature_reference_violations(Path::new("synthetic/Cargo.toml"), &weak, &root_manifest)
            .is_empty()
    );

    let sol_link_manifest = root.join("core/crates/solstone-core-sol-link/Cargo.toml");
    let sol_link_text = fs::read_to_string(&sol_link_manifest).expect("sol-link manifest reads");
    let sol_link = sol_link_text
        .parse::<DocumentMut>()
        .expect("sol-link manifest is valid TOML");
    let host = feature_members(
        feature_table(&sol_link).expect("sol-link has feature table"),
        "host",
    )
    .expect("sol-link host feature is an array");
    assert!(host.len() > 1, "host is a real nonempty aggregate feature");
    assert!(feature_reference_violations(&sol_link_manifest, &sol_link, &root_manifest).is_empty());

    let absent_default = "[features]\nhost = [\"dep:example\"]\n";
    let document = absent_default
        .parse::<DocumentMut>()
        .expect("synthetic default-free manifest parses");
    assert!(
        feature_reference_violations(
            Path::new("default-free/Cargo.toml"),
            &document,
            &root_manifest
        )
        .is_empty()
    );
}
