// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! macOS: Secure Enclave key agreement (not yet wired).

use crate::guard::KeyGuard;

pub(super) fn candidates() -> Vec<Box<dyn KeyGuard>> {
    Vec::new()
}

pub(super) fn by_name(_name: &str) -> Option<Box<dyn KeyGuard>> {
    None
}
