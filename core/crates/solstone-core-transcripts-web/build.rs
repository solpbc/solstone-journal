// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::env;
use std::fs;
use std::path::PathBuf;

include!("../../build-support/convey_asset_records.rs");

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let workspace = manifest.join("assets/transcripts/workspace.html");
    let script = manifest.join("assets/transcripts/transcripts.js");
    println!("cargo:rerun-if-changed={}", workspace.display());
    println!("cargo:rerun-if-changed={}", script.display());

    // Keep one reader template, with a distinct first read for each dashboard view.
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("output dir"));
    let memories = out.join("memories.html");
    let template = fs::read_to_string(&workspace).expect("reader template");
    let (_, reader) = template
        .split_once("<!-- view-contract -->")
        .expect("view contract");
    let fragment = format!(
        "<!-- first-read: /app/memories/{{day}} -> /app/transcripts/api/browser/day/{{day}} -->\n\
         <!-- open-day: /app/memories/ -> /app/transcripts/api/open-day?view=memories -->\n\
         <!-- view-contract -->{reader}"
    );
    fs::write(&memories, fragment).expect("memories workspace");
    let generated = format!(
        "const WORKSPACE: EmbeddedAsset = EmbeddedAsset {{ content_type: \"text/html; charset=utf-8\", bytes: include_bytes!({:?}) }};\n\
         const SCRIPT: EmbeddedAsset = EmbeddedAsset {{ content_type: \"text/javascript; charset=utf-8\", bytes: include_bytes!({:?}) }};\n",
        workspace, script,
    );
    fs::write(out.join("transcripts_assets.rs"), generated).expect("generated assets write");
    // What this crate serves to the dashboard, for the shell to hash and rewrite.
    AssetRecords::new()
        .file(
            "/app/transcripts/workspace",
            "assets/transcripts/workspace.html",
        )
        .built_file("/app/memories/workspace", &memories)
        .tree(
            "/app/transcripts/static",
            "assets/transcripts",
            &["workspace.html"],
        )
        .emit();
}
