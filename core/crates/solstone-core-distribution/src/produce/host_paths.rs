// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A produced tree names none of the absolute paths its produce built from.
//!
//! The lanes remap those paths at compile time. This is the check that they
//! did: every staged file's bytes are searched for this run's own work
//! directory, checkout, target directory, Rust sysroot, home directory and
//! `CARGO_HOME`, each as given and canonicalized. Only this run's exact paths
//! are searched, so a file that legitimately contains `/home/` (an app route
//! such as `/home/api/`) does not trip it. Compressed members are not opened.

use std::env;
use std::path::{Path, PathBuf};

use super::ProduceError;

/// Staged files the gate does not hold yet: the macOS Swift/Xcode helpers. Their
/// builds take no rustc remap, and they carry the checkout path in object and
/// source references until they get Swift prefix maps and a debug-map strip.
pub const NOT_YET_REMAPPED: &[&str] = &[
    "bin/cohere-coreml-helper",
    "bin/mlx-helper",
    "bin/parakeet-helper",
];

/// The cargo home a build in this environment reads crate sources from:
/// `CARGO_HOME`, else `$HOME/.cargo`. A relative `CARGO_HOME` is refused:
/// cargo resolves it against its own working directory, which is not ours, so
/// the remap and this gate could both miss the real path.
pub fn cargo_home() -> Result<PathBuf, ProduceError> {
    cargo_home_from(env::var_os("CARGO_HOME"), env::var_os("HOME"))
}

fn cargo_home_from(
    cargo_home: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Result<PathBuf, ProduceError> {
    if let Some(value) = cargo_home.filter(|value| !value.is_empty()) {
        let path = PathBuf::from(value);
        if path.is_absolute() {
            return Ok(path);
        }
        return Err(ProduceError::new(format!(
            "unexpected:\n  CARGO_HOME {} is relative; produce needs it absolute",
            path.display()
        )));
    }
    home.filter(|value| !value.is_empty())
        .map(|home| PathBuf::from(home).join(".cargo"))
        .ok_or_else(|| ProduceError::new("missing required:\n  CARGO_HOME or HOME"))
}

/// This run's absolute paths, each as written and canonicalized, with a
/// trailing separator so `/home/a` never matches `/home/api/`.
#[derive(Debug, Clone)]
pub struct HostPaths {
    /// (class and form, needle)
    needles: Vec<(String, Vec<u8>)>,
}

impl HostPaths {
    pub fn new(pairs: &[(&str, &Path)]) -> Self {
        let mut needles: Vec<(String, Vec<u8>)> = Vec::new();
        for (class, path) in pairs {
            let mut forms = vec![(path.to_path_buf(), "as given")];
            if let Ok(canonical) = path.canonicalize()
                && canonical != *path
            {
                forms.push((canonical, "canonical"));
            }
            for (form, form_name) in forms {
                let text = form.to_string_lossy();
                let trimmed = text.trim_end_matches(['/', '\\']);
                if trimmed.len() <= 1 {
                    continue;
                }
                let needle = format!("{trimmed}/").into_bytes();
                if !needles.iter().any(|(_, known)| known == &needle) {
                    needles.push((format!("{class} ({form_name})"), needle));
                }
            }
        }
        Self { needles }
    }

    /// The classes of host path `bytes` carries, in the order given to `new`.
    pub fn classes_in(&self, bytes: &[u8]) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for (class, needle) in &self.needles {
            if !found.contains(&class.as_str()) && find(bytes, needle).is_some() {
                found.push(class);
            }
        }
        found
    }

    /// The first hit of the first class `bytes` carries, with the path replaced
    /// by its class and followed by what comes after it, so a reader can tell a
    /// Rust panic location from a C file name or a configure string.
    pub fn first_excerpt(&self, bytes: &[u8]) -> Option<String> {
        self.needles.iter().find_map(|(class, needle)| {
            let at = find(bytes, needle)?;
            let tail: String = bytes[at + needle.len()..]
                .iter()
                .take(72)
                .take_while(|byte| byte.is_ascii_graphic())
                .map(|&byte| byte as char)
                .collect();
            Some(format!("<{class}>/{tail}"))
        })
    }

    /// Fails naming every staged file that carries one of this run's paths,
    /// which kinds of path it carries and an excerpt of its first hit. The paths
    /// themselves are not repeated.
    pub fn require_none<'a>(
        &self,
        staged: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    ) -> Result<usize, ProduceError> {
        let mut files_scanned = 0;
        let mut leaks = Vec::new();
        for (dest, bytes) in staged {
            files_scanned += 1;
            let classes = self.classes_in(bytes);
            if !classes.is_empty() {
                let excerpt = self.first_excerpt(bytes).unwrap_or_default();
                leaks.push(format!(
                    "  {dest}: {} (first: {excerpt})",
                    classes.join(", ")
                ));
            }
        }
        if leaks.is_empty() {
            return Ok(files_scanned);
        }
        Err(ProduceError::new(format!(
            "unexpected:\n  staged files name a build-host path\n{}",
            leaks.join("\n")
        )))
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let (&first, rest) = needle.split_first()?;
    let mut at = 0;
    while let Some(offset) = haystack[at..].iter().position(|&byte| byte == first) {
        let start = at + offset + 1;
        if haystack[start..].starts_with(rest) {
            return Some(start - 1);
        }
        at = start;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_scan_counts_each_visited_file() {
        let paths = HostPaths::new(&[("work directory", Path::new("/build"))]);
        assert_eq!(
            paths
                .require_none([("bin/a", &b"clean"[..]), ("bin/b", &b""[..])])
                .unwrap(),
            2
        );
    }

    #[test]
    fn a_cargo_registry_path_is_named_by_its_class() {
        let paths = HostPaths::new(&[
            ("work directory", Path::new("/var/tmp/w")),
            ("CARGO_HOME", Path::new("/home/b/.cargo")),
        ]);
        let blob = b"\0panicked at /home/b/.cargo/registry/src/index/tokio-1/src/lib.rs\0";
        assert_eq!(paths.classes_in(blob), vec!["CARGO_HOME (as given)"]);
        let error = paths
            .require_none([
                ("bin/solstone-core", &blob[..]),
                ("share/ok.txt", &b"fine"[..]),
            ])
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(
                "bin/solstone-core: CARGO_HOME (as given) (first: <CARGO_HOME (as given)>/registry/src/index/tokio-1/src/lib.rs)"
            ),
            "{error}"
        );
        assert!(!error.contains("share/ok.txt"), "{error}");
        assert!(!error.contains("/home/b"), "{error}");
    }

    #[test]
    fn a_route_sharing_the_home_prefix_is_not_a_leak() {
        let paths = HostPaths::new(&[("home directory", Path::new("/home/a"))]);
        assert!(paths.classes_in(b"GET /home/api/week /home/a").is_empty());
        assert_eq!(
            paths.classes_in(b"x /home/a/src/y.rs"),
            vec!["home directory (as given)"]
        );
        assert!(
            paths
                .require_none([("bin/x", &b"/home/api/pulse"[..])])
                .is_ok()
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_path_is_found_by_its_canonical_form() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real");
        std::fs::create_dir(&real).unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let paths = HostPaths::new(&[("work directory", link.as_path())]);
        let canonical = real.canonicalize().unwrap();
        let blob = format!("at {}/out/x.rs", canonical.display());
        assert_eq!(
            paths.classes_in(blob.as_bytes()),
            vec!["work directory (canonical)"]
        );
    }

    #[test]
    fn a_root_or_empty_path_is_never_a_needle() {
        let paths = HostPaths::new(&[("home directory", Path::new("/")), ("x", Path::new(""))]);
        assert!(paths.classes_in(b"/usr/lib/anything/").is_empty());
    }

    #[test]
    fn a_needle_at_the_very_end_or_overlapping_a_false_start_is_found() {
        let paths = HostPaths::new(&[("w", Path::new("/aa"))]);
        assert_eq!(paths.classes_in(b"//a/aa/"), vec!["w (as given)"]);
        assert!(paths.classes_in(b"/aa").is_empty());
    }

    #[test]
    fn cargo_home_falls_back_to_home_and_refuses_what_it_cannot_trust() {
        let root = env::temp_dir();
        let home = root.join("builder");
        let fallback = home.join(".cargo");
        let explicit = root.join("cargo");
        let home_var = Some(home.into_os_string());
        assert_eq!(cargo_home_from(None, home_var.clone()).unwrap(), fallback);
        assert_eq!(
            cargo_home_from(Some(explicit.clone().into_os_string()), home_var.clone()).unwrap(),
            explicit
        );
        assert_eq!(
            cargo_home_from(Some("".into()), home_var.clone()).unwrap(),
            fallback
        );
        assert!(cargo_home_from(Some("rel/cargo".into()), home_var).is_err());
        assert!(cargo_home_from(None, None).is_err());
        assert!(cargo_home_from(None, Some("".into())).is_err());
    }
}
