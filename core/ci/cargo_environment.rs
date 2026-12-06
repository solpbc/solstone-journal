// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::{OsStr, OsString};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

// Cargo supplies package metadata to `run` and `test` processes. Reusing that
// metadata or the parent package's build output directory as nested Cargo inputs
// invalidates build scripts that track them, including ring. Preserve caller-owned
// Cargo/build/runtime settings; Cargo supplies each child's own OUT_DIR.
pub fn clear_package_environment(command: &mut Command) {
    let keys: Vec<_> = std::env::vars_os()
        .map(|(key, _)| key)
        .chain(command.get_envs().map(|(key, _)| key.to_os_string()))
        .filter(|key| {
            key.to_str().is_some_and(|key| {
                key.starts_with("CARGO_PKG_")
                    || matches!(
                        key,
                        "CARGO_MANIFEST_DIR"
                            | "CARGO_MANIFEST_PATH"
                            | "CARGO_MANIFEST_LINKS"
                            | "OUT_DIR"
                    )
            })
        })
        .collect();
    for key in keys {
        command.env_remove(key);
    }
}

fn component_eq(actual: &OsStr, expected_ascii_lower: &str) -> bool {
    #[cfg(windows)]
    {
        actual
            .to_str()
            .is_some_and(|value| value.eq_ignore_ascii_case(expected_ascii_lower))
    }
    #[cfg(not(windows))]
    {
        actual == OsStr::new(expected_ascii_lower)
    }
}

fn path_component_eq(left: Component<'_>, right: Component<'_>) -> bool {
    #[cfg(windows)]
    {
        let left = left.as_os_str();
        let right = right.as_os_str();
        match (left.to_str(), right.to_str()) {
            (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
            _ => left == right,
        }
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

fn paths_equal(left: &Path, right: &Path) -> bool {
    let mut left_parts = left.components();
    let mut right_parts = right.components();
    loop {
        match (left_parts.next(), right_parts.next()) {
            (Some(a), Some(b)) if path_component_eq(a, b) => {}
            (None, None) => return true,
            _ => return false,
        }
    }
}

/// Extract `(bin_dir, toolchain_name)` when `program` points directly at a
/// rustup toolchain's `cargo` binary (`.../toolchains/<toolchain>/bin/cargo[.exe]`).
/// Returns `None` for bare names, relative paths, and rustup proxy shims.
pub fn rustup_toolchain_from_program(program: &Path) -> Option<(PathBuf, OsString)> {
    if !program.is_absolute() {
        return None;
    }
    let file_name = program.file_name()?;
    let is_cargo = if cfg!(windows) {
        component_eq(file_name, "cargo") || component_eq(file_name, "cargo.exe")
    } else {
        component_eq(file_name, "cargo")
    };
    if !is_cargo {
        return None;
    }
    let bin_dir = program.parent()?;
    if !component_eq(bin_dir.file_name()?, "bin") {
        return None;
    }
    let toolchain_dir = bin_dir.parent()?;
    let toolchain = toolchain_dir.file_name()?;
    if toolchain.is_empty() {
        return None;
    }
    let toolchains_dir = toolchain_dir.parent()?;
    if !component_eq(toolchains_dir.file_name()?, "toolchains") {
        return None;
    }
    Some((bin_dir.to_path_buf(), toolchain.to_os_string()))
}

/// Prepend `bin_dir` to `PATH` unless it is already the first entry.
/// Empty `PATH` returns `bin_dir` alone without introducing an empty element.
pub fn prepend_path_dir(
    current_path: Option<&OsStr>,
    bin_dir: &Path,
) -> Result<Option<OsString>, std::env::JoinPathsError> {
    let Some(current) = current_path.filter(|value| !value.is_empty()) else {
        return std::env::join_paths(std::iter::once(bin_dir)).map(Some);
    };
    let existing: Vec<PathBuf> = std::env::split_paths(current).collect();
    if existing
        .first()
        .is_some_and(|first| paths_equal(first, bin_dir))
    {
        return Ok(None);
    }
    std::env::join_paths(std::iter::once(bin_dir.to_path_buf()).chain(existing)).map(Some)
}

/// Pin `RUSTUP_TOOLCHAIN` and prepend the toolchain `bin` directory onto `PATH`
/// when launching a direct rustup toolchain `cargo` binary without an explicit
/// `RUSTUP_TOOLCHAIN` override. Leaves `RUSTC` untouched.
pub fn apply_rustup_toolchain_pin(
    command: &mut Command,
    program: &Path,
    current_toolchain: Option<&OsStr>,
    current_path: Option<&OsStr>,
    has_sibling_rustc: impl FnOnce(&Path) -> bool,
) {
    if current_toolchain.is_some_and(|value| !value.is_empty()) {
        return;
    }
    let Some((bin_dir, toolchain)) = rustup_toolchain_from_program(program) else {
        return;
    };
    if !has_sibling_rustc(&bin_dir) {
        return;
    }
    command.env("RUSTUP_TOOLCHAIN", &toolchain);
    match prepend_path_dir(current_path, &bin_dir) {
        Ok(Some(updated_path)) => {
            command.env("PATH", updated_path);
        }
        Ok(None) => {}
        Err(error) => {
            eprintln!(
                "cargo_environment: could not prepend {} to PATH ({error}); continuing with RUSTUP_TOOLCHAIN set",
                bin_dir.display()
            );
        }
    }
}

pub fn cargo_command(program: impl AsRef<OsStr>) -> Command {
    let program = program.as_ref();
    let mut command = Command::new(program);
    clear_package_environment(&mut command);
    let current_toolchain = std::env::var_os("RUSTUP_TOOLCHAIN");
    let current_path = std::env::var_os("PATH");
    let rustc_name = if cfg!(windows) { "rustc.exe" } else { "rustc" };
    apply_rustup_toolchain_pin(
        &mut command,
        Path::new(program),
        current_toolchain.as_deref(),
        current_path.as_deref(),
        |bin_dir| bin_dir.join(rustc_name).is_file(),
    );
    command
}
