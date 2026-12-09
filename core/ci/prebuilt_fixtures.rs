// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::PathBuf;

use sha2::{Digest, Sha256};

pub const REQUIRE_PREBUILT_ENV: &str = "SOLSTONE_WIN_CI_REQUIRE_PREBUILT";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrebuiltFixtureSpec {
    pub package: &'static str,
    pub binary: &'static str,
    pub path_env: &'static str,
    pub sha256_env: &'static str,
}

pub const PREBUILT_FIXTURES: &[PrebuiltFixtureSpec] = &[
    PrebuiltFixtureSpec {
        package: "solstone-core",
        binary: "solstone-core",
        path_env: "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE",
        sha256_env: "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256",
    },
    PrebuiltFixtureSpec {
        package: "solstone-core-describe",
        binary: "solstone-core-describe",
        path_env: "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_DESCRIBE",
        sha256_env: "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_DESCRIBE_SHA256",
    },
    PrebuiltFixtureSpec {
        package: "solstone-core-depict",
        binary: "solstone-core-depict",
        path_env: "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_DEPICT",
        sha256_env: "SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_DEPICT_SHA256",
    },
];

pub fn lookup_fixture_spec(package: &str, binary: &str) -> Option<&'static PrebuiltFixtureSpec> {
    PREBUILT_FIXTURES
        .iter()
        .find(|spec| spec.package == package && spec.binary == binary)
}

pub fn is_valid_lowercase_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn read_utf8_env(
    key: &str,
    env_lookup: &mut impl FnMut(&str) -> Option<OsString>,
) -> Result<Option<String>, String> {
    match env_lookup(key) {
        None => Ok(None),
        Some(raw) => raw
            .into_string()
            .map(Some)
            .map_err(|_| format!("environment variable {key} contains non-UTF-8 data")),
    }
}

pub fn resolve_prebuilt_fixture_with_env(
    package: &str,
    binary: &str,
    mut env_lookup: impl FnMut(&str) -> Option<OsString>,
) -> Result<Option<(PathBuf, String)>, String> {
    let strict = match read_utf8_env(REQUIRE_PREBUILT_ENV, &mut env_lookup)? {
        None => false,
        Some(ref value) if value.is_empty() => false,
        Some(ref value) if value == "1" => true,
        Some(other) => {
            return Err(format!(
                "invalid {REQUIRE_PREBUILT_ENV}={other:?}; must be unset, empty, or \"1\""
            ));
        }
    };

    let Some(spec) = lookup_fixture_spec(package, binary) else {
        if strict {
            return Err(format!(
                "{REQUIRE_PREBUILT_ENV}=1 has no prebuilt fixture mapping for {package}/{binary}"
            ));
        }
        return Ok(None);
    };

    let raw_path = read_utf8_env(spec.path_env, &mut env_lookup)?;
    let raw_digest = read_utf8_env(spec.sha256_env, &mut env_lookup)?;
    let has_path = raw_path.as_deref().is_some_and(|v| !v.is_empty());
    let has_digest = raw_digest.as_deref().is_some_and(|v| !v.is_empty());

    if !has_path && !has_digest {
        if strict {
            return Err(format!(
                "{REQUIRE_PREBUILT_ENV}=1 requires {} and {} for {package}/{binary}",
                spec.path_env, spec.sha256_env
            ));
        }
        return Ok(None);
    }

    if !has_path || !has_digest {
        return Err(format!(
            "partial prebuilt fixture configuration for {package}/{binary}: both {} and {} must be set",
            spec.path_env, spec.sha256_env
        ));
    }

    let path_str = raw_path.unwrap();
    let expected_digest = raw_digest.unwrap();

    if !is_valid_lowercase_sha256_hex(&expected_digest) {
        return Err(format!(
            "{} must be 64 lowercase hexadecimal characters, got {:?}",
            spec.sha256_env, expected_digest
        ));
    }

    let path = PathBuf::from(&path_str);
    if !path.is_absolute() {
        return Err(format!(
            "{} must be an absolute path, got {:?}",
            spec.path_env, path_str
        ));
    }

    let metadata = fs::metadata(&path)
        .map_err(|err| format!("{} path {:?} is unreadable: {err}", spec.path_env, path_str))?;
    if !metadata.is_file() {
        return Err(format!(
            "{} path {:?} is not a regular file",
            spec.path_env, path_str
        ));
    }

    let mut file = fs::File::open(&path)
        .map_err(|err| format!("open prebuilt fixture {:?}: {err}", path_str))?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher)
        .map_err(|err| format!("hash prebuilt fixture {:?}: {err}", path_str))?;
    let actual_digest = format!("{:x}", hasher.finalize());

    if actual_digest != expected_digest {
        return Err(format!(
            "prebuilt fixture digest mismatch for {package}/{binary} at {:?}: expected {expected_digest}, actual {actual_digest}",
            path_str
        ));
    }

    Ok(Some((path, actual_digest)))
}

pub fn resolve_prebuilt_fixture(
    package: &str,
    binary: &str,
) -> Result<Option<(PathBuf, String)>, String> {
    resolve_prebuilt_fixture_with_env(package, binary, |key| std::env::var_os(key))
}
