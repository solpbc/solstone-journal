// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("repository root")
        .to_path_buf()
}

#[test]
fn cargo_build_stages_the_public_solstone_launcher_beside_its_native_sibling() {
    let native = Path::new(env!("CARGO_BIN_EXE_solstone-core-sol"));
    let profile_dir = native.parent().expect("native binary profile directory");
    let launcher = profile_dir.join("solstone");
    let source = repository_root().join("scripts/root-launchers/solstone");

    assert!(
        launcher.is_file(),
        "launcher missing: {}",
        launcher.display()
    );
    assert_ne!(
        fs::metadata(&launcher)
            .expect("launcher metadata")
            .permissions()
            .mode()
            & 0o111,
        0,
        "launcher is not executable: {}",
        launcher.display()
    );
    assert_eq!(
        fs::read(&launcher).expect("read staged launcher"),
        fs::read(&source).expect("read source launcher")
    );

    let output = Command::new(&launcher)
        .arg("--help")
        .env_remove("SOLSTONE_LOCALE")
        .output()
        .expect("run staged launcher");
    assert!(
        output.status.success(),
        "staged launcher failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.starts_with(b"solstone - "),
        "unexpected staged launcher stdout: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}
