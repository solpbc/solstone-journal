// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Where the Core ML speech helper that ships inside the macOS package lives.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Environment override for the helper path (development and tests).
pub const COHERE_COREML_HELPER_ENV_KEY: &str = "SOLSTONE_COHERE_COREML_HELPER";
const HELPER_NAME: &str = "cohere-coreml-helper";
const HELPER_SOURCE_RELATIVE: &str = "solstone-core-transcribe/cohere-coreml-helper";

/// Find the helper: the override, then beside the running executable
/// (`bin/` in an installed runtime), then a source build in debug builds.
///
/// The override is returned as given, so a wrong one fails instead of falling through.
#[must_use]
pub fn resolve_cohere_coreml_helper() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok();
    #[cfg(any(debug_assertions, test))]
    let manifest_directory = Some(Path::new(env!("CARGO_MANIFEST_DIR")));
    #[cfg(not(any(debug_assertions, test)))]
    let manifest_directory: Option<&Path> = None;
    resolve_from(
        std::env::var_os(COHERE_COREML_HELPER_ENV_KEY),
        executable.as_deref(),
        manifest_directory,
    )
}

fn resolve_from(
    override_value: Option<OsString>,
    executable: Option<&Path>,
    manifest_directory: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(value) = override_value {
        let path = PathBuf::from(value);
        return path.is_absolute().then_some(path);
    }
    if let Some(parent) = executable.and_then(Path::parent) {
        let candidates = [
            parent.join(HELPER_NAME),
            parent.join("bin").join(HELPER_NAME),
            parent
                .parent()
                .map(|root| root.join("bin").join(HELPER_NAME))
                .unwrap_or_default(),
        ];
        if let Some(found) = candidates.into_iter().find(|path| path.is_file()) {
            return Some(found);
        }
    }
    manifest_directory.and_then(|directory| {
        directory
            .ancestors()
            .map(|ancestor| {
                ancestor
                    .join(HELPER_SOURCE_RELATIVE)
                    .join(".build")
                    .join("release")
                    .join(HELPER_NAME)
            })
            .find(|path| path.is_file())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_resolution_prefers_override_then_installed_then_source() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("runtime").join("bin").join("solstone");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        let absolute = dir.path().join("override").join("helper");
        assert_eq!(
            resolve_from(Some(absolute.clone().into()), Some(&exe), None),
            Some(absolute)
        );
        assert_eq!(
            resolve_from(Some("relative".into()), Some(&exe), None),
            None
        );
        assert_eq!(resolve_from(None, Some(&exe), None), None);

        let crates = dir.path().join("crates");
        let source = crates.join("some-crate");
        let built = crates
            .join(HELPER_SOURCE_RELATIVE)
            .join(".build")
            .join("release")
            .join(HELPER_NAME);
        std::fs::create_dir_all(built.parent().unwrap()).unwrap();
        std::fs::write(&built, b"").unwrap();
        assert_eq!(resolve_from(None, Some(&exe), Some(&source)), Some(built));

        let installed = exe.parent().unwrap().join(HELPER_NAME);
        std::fs::write(&installed, b"").unwrap();
        assert_eq!(
            resolve_from(None, Some(&exe), Some(&source)),
            Some(installed)
        );
    }
}
