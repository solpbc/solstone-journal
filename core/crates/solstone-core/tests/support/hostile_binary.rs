// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Real copied binaries in marker-free paths for terminal-sanitization tests.

use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn copied_binary(binary_dir: &Path) -> PathBuf {
    fs::create_dir_all(binary_dir).expect("isolated binary directory");
    assert!(
        !binary_dir
            .ancestors()
            .any(|ancestor| ancestor.join("pyproject.toml").is_file()),
        "isolated binary is outside checkout markers"
    );
    let copy = binary_dir.join("solstone-core");
    place_executable(Path::new(env!("CARGO_BIN_EXE_solstone-core")), &copy);
    copy
}

/// Place an executable without this process ever opening it for writing. A
/// child started on another test thread holds a copy of every descriptor this
/// process has open until it execs, so a binary this process just wrote can
/// refuse to run ("Text file busy", os error 26). A short-lived `cp` writes it
/// under a staging name and has exited before the file is renamed into place.
#[cfg(unix)]
fn place_executable(source: &Path, path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    let mut staging = path.as_os_str().to_owned();
    staging.push(".staging");
    let status = Command::new("cp")
        .arg(source)
        .arg(&staging)
        .status()
        .expect("start the executable copy");
    assert!(status.success(), "copy {} failed", source.display());
    fs::set_permissions(&staging, fs::Permissions::from_mode(0o755))
        .expect("copied binary remains executable");
    fs::rename(&staging, path).expect("place the executable");
}

/// A Windows child inherits only the handles it is given, so a plain copy is
/// enough there.
#[cfg(not(unix))]
fn place_executable(source: &Path, path: &Path) {
    fs::copy(source, path).expect("copy real binary");
}

pub(super) fn hostile_binary(component: &str) -> (tempfile::TempDir, PathBuf) {
    let temporary = tempfile::Builder::new()
        .prefix("solstone-hostile-executable-")
        .tempdir_in("/var/tmp")
        .expect("isolated hostile binary root");
    let binary_dir = temporary.path().join(component);
    let binary = copied_binary(&binary_dir);
    (temporary, binary)
}
