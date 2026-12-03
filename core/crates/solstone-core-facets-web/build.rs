// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

include!("../../build-support/convey_asset_records.rs");

const EXPERIENCES_WORKSPACE: &str = "assets/experiences/workspace.html";
const SHARING_SCRIPT: &str = "assets/experiences/sharing.js";
const SHARING_ROUTE: &str = "/app/experiences/static/sharing.js";

// What this crate serves to the dashboard, for the shell to hash and rewrite.
fn main() {
    let mut records = AssetRecords::new();
    records
        .file(
            "/app/activities/workspace",
            "assets/activities/workspace.html",
        )
        .file("/app/curation/workspace", "assets/curation/workspace.html")
        .tree(
            "/app/curation/static",
            "assets/curation",
            &["workspace.html"],
        );
    if std::env::var_os("CARGO_FEATURE_SOCIAL_MEMORY_DEV").is_some() {
        // Builds with sharing carry the sharing screens: the experiences page
        // loads their script ahead of its own, and the script is served.
        let page = experiences_page_with_sharing();
        records
            .built_file("/app/experiences/workspace", &page)
            .file(SHARING_ROUTE, SHARING_SCRIPT);
    } else {
        records.file("/app/experiences/workspace", EXPERIENCES_WORKSPACE);
    }
    records.emit();
}

/// The experiences page with the sharing script's tag ahead of its own script,
/// written to this build's output.
fn experiences_page_with_sharing() -> std::path::PathBuf {
    let manifest =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let source = manifest.join(EXPERIENCES_WORKSPACE);
    println!("cargo:rerun-if-changed={}", source.display());
    let page = std::fs::read_to_string(&source).expect("experiences page readable");
    let script = "\n<script>\n";
    let at = page
        .find(script)
        .expect("the experiences page has its own script");
    let tag = format!("\n<script src=\"{SHARING_ROUTE}\"></script>");
    let built = format!("{}{tag}{}", &page[..at], &page[at..]);
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("output dir"));
    let path = out.join("experiences-workspace.html");
    if std::fs::read_to_string(&path).ok().as_deref() != Some(built.as_str()) {
        std::fs::write(&path, built).expect("experiences page with sharing writes");
    }
    path
}
