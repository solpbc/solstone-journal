// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Version comparison helpers and forward-only rollback refusal.
//!
//! Managed Linux updates move forward only. Retained version directories stay
//! on disk so a running journal keeps serving until restart and an interrupted
//! install can restore its previous symlink, never to downgrade an install.

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};

pub const DOWNGRADE_REFUSED_MESSAGE: &str =
    "downgrades and rollbacks are not supported; updates move forward only.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollbackRefusal {
    pub code: String,
    pub message: String,
}

impl std::fmt::Display for RollbackRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for RollbackRefusal {}

pub fn compare_semver_3part(a: &str, b: &str) -> Option<Ordering> {
    let a_parts: Vec<&str> = a.split('.').collect();
    let b_parts: Vec<&str> = b.split('.').collect();
    if a_parts.len() != 3 || b_parts.len() != 3 {
        return None;
    }

    for (p_a, p_b) in a_parts.iter().zip(b_parts.iter()) {
        let n_a = p_a.parse::<u64>().ok()?;
        let n_b = p_b.parse::<u64>().ok()?;
        match n_a.cmp(&n_b) {
            Ordering::Equal => continue,
            other => return Some(other),
        }
    }
    Some(Ordering::Equal)
}

pub fn version_is_older(left: &str, right: &str) -> bool {
    compare_semver_3part(left, right) == Some(Ordering::Less)
}

#[derive(Debug, Clone)]
pub struct ReleaseMetadata {
    pub version: String,
    pub epoch: String,
    pub retention_window: u32,
    pub reader_min: Option<String>,
    pub reader_max: Option<String>,
}

pub fn parse_release_metadata(release_file: &Path) -> Option<ReleaseMetadata> {
    let content = fs::read_to_string(release_file).ok()?;
    let mut version = None;
    let mut epoch = None;
    let mut window = None;
    let mut r_min = None;
    let mut r_max = None;

    for line in content.lines() {
        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "version" => version = Some(v.trim().to_owned()),
                "upgrade_epoch" => epoch = Some(v.trim().to_owned()),
                "retention_window" => window = v.trim().parse::<u32>().ok(),
                "state_reader_min" => r_min = Some(v.trim().to_owned()),
                "state_reader_max" => r_max = Some(v.trim().to_owned()),
                _ => {}
            }
        }
    }

    Some(ReleaseMetadata {
        version: version?,
        epoch: epoch?,
        retention_window: window?,
        reader_min: r_min,
        reader_max: r_max,
    })
}

fn forward_only_refusal() -> RollbackRefusal {
    RollbackRefusal {
        code: "downgrade-refused".to_owned(),
        message: DOWNGRADE_REFUSED_MESSAGE.to_owned(),
    }
}

pub fn check_target_admissibility(
    prefix: &Path,
    installed_version: &str,
    target_version: &str,
) -> Result<PathBuf, RollbackRefusal> {
    check_target_admissibility_in(
        solstone_core_cli_copy::ENGLISH,
        prefix,
        installed_version,
        target_version,
    )
}

pub fn check_target_admissibility_in(
    _locale: &str,
    _prefix: &Path,
    _installed_version: &str,
    _target_version: &str,
) -> Result<PathBuf, RollbackRefusal> {
    Err(forward_only_refusal())
}

pub fn select_newest_admissible_rollback(
    prefix: &Path,
    installed_version: &str,
) -> Result<(String, PathBuf), RollbackRefusal> {
    select_newest_admissible_rollback_in(solstone_core_cli_copy::ENGLISH, prefix, installed_version)
}

pub fn select_newest_admissible_rollback_in(
    _locale: &str,
    _prefix: &Path,
    _installed_version: &str,
) -> Result<(String, PathBuf), RollbackRefusal> {
    Err(forward_only_refusal())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollback_helpers_always_refuse_forward_only() {
        let dir = Path::new("/nonexistent");
        let err = check_target_admissibility(dir, "2.0.101", "2.0.100").unwrap_err();
        assert_eq!(err.code, "downgrade-refused");
        let err = select_newest_admissible_rollback(dir, "2.0.101").unwrap_err();
        assert_eq!(err.code, "downgrade-refused");
    }

    #[test]
    fn semver_comparison_orders_numerically() {
        assert!(version_is_older("2.0.9", "2.0.10"));
        assert!(!version_is_older("2.0.10", "2.0.10"));
        assert!(!version_is_older("2.1.0", "2.0.99"));
        assert_eq!(compare_semver_3part("2.0", "2.0.0"), None);
    }
}
