// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What restic's exit code says, in the words the journal keeps.

pub fn reason_for_returncode(returncode: i32) -> &'static str {
    match returncode {
        3 => "incomplete",
        10 => "repo_missing",
        11 => "locked",
        12 => "auth_failed",
        124 => "timeout",
        _ => "failed",
    }
}
