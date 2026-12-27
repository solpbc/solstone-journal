// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Version comparison helpers and forward-only refusal copy.
//!
//! Managed Linux updates move forward only. Retained version directories stay
//! on disk so a running journal keeps serving until restart and an interrupted
//! install can restore its previous symlink, never to downgrade an install.

use std::cmp::Ordering;

pub const DOWNGRADE_REFUSED_MESSAGE: &str =
    "downgrades and rollbacks are not supported; updates move forward only.";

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_orders_numerically() {
        assert_eq!(
            compare_semver_3part("2.0.9", "2.0.10"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_semver_3part("2.0.10", "2.0.10"),
            Some(Ordering::Equal)
        );
        assert_eq!(
            compare_semver_3part("2.1.0", "2.0.99"),
            Some(Ordering::Greater)
        );
        assert_eq!(compare_semver_3part("2.0", "2.0.0"), None);
    }
}
