// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[path = "src/snapshot_index.rs"]
mod snapshot_index;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn write_if_changed(path: &Path, content: &str) {
    if fs::read_to_string(path).ok().as_deref() == Some(content) {
        return;
    }
    fs::write(path, content)
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", path.display()));
}

fn main() {
    let manifest_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR must be set by Cargo"),
    );
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR must be set by Cargo"));
    let pins_dir = manifest_dir.join("pins");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/snapshot_index.rs");
    println!("cargo:rerun-if-changed=pins");

    let snapshots = snapshot_index::discover_snapshots(&pins_dir)
        .unwrap_or_else(|error| panic!("origin pin snapshot discovery failed: {error}"));
    for entry in &snapshots {
        println!("cargo:rerun-if-changed=pins/{}", entry.file_name);
    }

    let generated = snapshot_index::render_snapshots_module(&snapshots)
        .unwrap_or_else(|error| panic!("origin pin snapshot codegen failed: {error}"));
    write_if_changed(&out_dir.join("pin_snapshots.rs"), &generated);
}
