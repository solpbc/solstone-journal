// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Internal errors for profile construction and ledger operations.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProfileError {
    detail: String,
    /// The name asked for is both a person's and a thing's, or may be a
    /// person's.
    pub(crate) name_unclear: bool,
}

pub(crate) type ProfileResult<T> = Result<T, ProfileError>;

impl ProfileError {
    pub(crate) fn internal(error: impl fmt::Display) -> Self {
        Self {
            detail: error.to_string(),
            name_unclear: false,
        }
    }

    pub(crate) fn name_may_be(name: &str, person: &str, id: &str) -> Self {
        Self {
            detail: format!("'{name}' may be {person}: use the entity id, {id}"),
            name_unclear: true,
        }
    }

    pub(crate) fn name_unclear(name: &str, ids: &[&str]) -> Self {
        Self {
            detail: format!(
                "several share the name '{name}': use an entity id, {}",
                ids.join(" or ")
            ),
            name_unclear: true,
        }
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl std::error::Error for ProfileError {}
